use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use serde::{Deserialize, Serialize};
use tauri::State;
use axum::{
    extract::{Multipart, Path as AxumPath, State as AxumState},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;
use tokio::sync::oneshot;
use local_ip_address::list_afinet_netifas;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UploadedFileInfo {
    pub filename: String,
    pub size: u64,
    pub time: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub mod_time: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ServerStatus {
    pub is_running: bool,
    pub port: u16,
    pub share_dir: String,
    pub local_ips: Vec<String>,
    pub upload_count: usize,
}

pub struct LanShareState {
    pub is_running: Arc<AtomicBool>,
    pub port: Arc<Mutex<u16>>,
    pub share_dir: Arc<Mutex<PathBuf>>,
    pub upload_history: Arc<Mutex<Vec<UploadedFileInfo>>>,
    pub shutdown_tx: Arc<Mutex<Option<oneshot::Sender<()>>>>,
}

impl LanShareState {
    pub fn new() -> Self {
        let default_dir = dirs_next().unwrap_or_else(|| PathBuf::from("./shared"));
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            port: Arc::new(Mutex::new(8888)),
            share_dir: Arc::new(Mutex::new(default_dir)),
            upload_history: Arc::new(Mutex::new(Vec::new())),
            shutdown_tx: Arc::new(Mutex::new(None)),
        }
    }
}

fn dirs_next() -> Option<PathBuf> {
    if let Some(user_dirs) = dirs::download_dir() {
        let path = user_dirs.join("ToolkitShare");
        let _ = fs::create_dir_all(&path);
        return Some(path);
    }
    let fallback = PathBuf::from("ToolkitShare");
    let _ = fs::create_dir_all(&fallback);
    Some(fallback)
}

pub fn get_local_ips_internal() -> Vec<String> {
    let mut ips = Vec::new();
    if let Ok(network_interfaces) = list_afinet_netifas() {
        for (_name, ip) in network_interfaces {
            if ip.is_ipv4() && !ip.is_loopback() {
                let ip_str = ip.to_string();
                if !ips.contains(&ip_str) {
                    ips.push(ip_str);
                }
            }
        }
    }
    if ips.is_empty() {
        ips.push("127.0.0.1".to_string());
    }
    ips
}

#[tauri::command]
pub fn get_lan_ips() -> Result<Vec<String>, String> {
    Ok(get_local_ips_internal())
}

#[tauri::command]
pub fn get_lan_share_status(state: State<LanShareState>) -> Result<ServerStatus, String> {
    let is_running = state.is_running.load(Ordering::Relaxed);
    let port = *state.port.lock().unwrap();
    let share_dir = state.share_dir.lock().unwrap().to_string_lossy().to_string();
    let local_ips = get_local_ips_internal();
    let upload_count = state.upload_history.lock().unwrap().len();

    Ok(ServerStatus {
        is_running,
        port,
        share_dir,
        local_ips,
        upload_count,
    })
}

#[tauri::command]
pub fn get_upload_history(state: State<LanShareState>) -> Result<Vec<UploadedFileInfo>, String> {
    Ok(state.upload_history.lock().unwrap().clone())
}

#[tauri::command]
pub fn open_lan_share_dir(state: State<LanShareState>) -> Result<(), String> {
    let dir = state.share_dir.lock().unwrap().clone();
    if !dir.exists() {
        let _ = fs::create_dir_all(&dir);
    }
    
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        Command::new("explorer")
            .arg(&dir)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Clone)]
struct AppState {
    share_dir: Arc<Mutex<PathBuf>>,
    upload_history: Arc<Mutex<Vec<UploadedFileInfo>>>,
}

#[tauri::command]
pub async fn start_lan_share_server(
    port: Option<u16>,
    share_dir: Option<String>,
    state: State<'_, LanShareState>,
) -> Result<ServerStatus, String> {
    if state.is_running.load(Ordering::Relaxed) {
        return get_lan_share_status(state);
    }

    let listen_port = port.unwrap_or(8888);
    let target_dir = if let Some(d) = share_dir {
        PathBuf::from(d)
    } else {
        state.share_dir.lock().unwrap().clone()
    };

    if !target_dir.exists() {
        fs::create_dir_all(&target_dir).map_err(|e| format!("无法创建目录: {}", e))?;
    }

    *state.port.lock().unwrap() = listen_port;
    *state.share_dir.lock().unwrap() = target_dir.clone();

    let app_state = AppState {
        share_dir: Arc::new(Mutex::new(target_dir)),
        upload_history: state.upload_history.clone(),
    };

    let app = Router::new()
        .route("/", get(serve_index))
        .route("/api/info", get(handle_api_info))
        .route("/api/files", get(handle_list_files))
        .route("/api/download/:filename", get(handle_download_file))
        .route("/api/upload", post(handle_upload_file))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = format!("0.0.0.0:{}", listen_port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("启动局域网服务失败 (端口 {} 可能已被占用): {}", listen_port, e))?;

    let (tx, rx) = oneshot::channel::<()>();
    *state.shutdown_tx.lock().unwrap() = Some(tx);
    state.is_running.store(true, Ordering::Relaxed);

    let is_running_clone = state.is_running.clone();
    
    tauri::async_runtime::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = rx.await;
            })
            .await
            .ok();
        is_running_clone.store(false, Ordering::Relaxed);
    });

    get_lan_share_status(state)
}

#[tauri::command]
pub fn stop_lan_share_server(state: State<LanShareState>) -> Result<(), String> {
    if let Some(tx) = state.shutdown_tx.lock().unwrap().take() {
        let _ = tx.send(());
    }
    state.is_running.store(false, Ordering::Relaxed);
    Ok(())
}

// Axum Handlers

async fn serve_index() -> Html<&'static str> {
    Html(MOBILE_INDEX_HTML)
}

async fn handle_api_info(
    AxumState(state): AxumState<AppState>,
) -> impl IntoResponse {
    let dir = state.share_dir.lock().unwrap().to_string_lossy().to_string();
    let hostname = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "Windows PC".to_string());

    let info = serde_json::json!({
        "device_name": hostname,
        "share_dir": dir,
    });
    (StatusCode::OK, axum::Json(info))
}

async fn handle_list_files(
    AxumState(state): AxumState<AppState>,
) -> impl IntoResponse {
    let dir = state.share_dir.lock().unwrap().clone();
    let mut files = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let metadata = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };

            let name = entry.file_name().to_string_lossy().to_string();
            let size = metadata.len();
            let is_dir = metadata.is_dir();
            
            let mod_time = metadata.modified()
                .ok()
                .and_then(|t| {
                    use std::time::UNIX_EPOCH;
                    t.duration_since(UNIX_EPOCH).ok().map(|d| {
                        let secs = d.as_secs();
                        chrono_format_time(secs)
                    })
                })
                .unwrap_or_else(|| "-".to_string());

            files.push(FileInfo {
                name,
                size,
                is_dir,
                mod_time,
            });
        }
    }

    files.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    (StatusCode::OK, axum::Json(files))
}

fn chrono_format_time(epoch_secs: u64) -> String {
    let days = epoch_secs / 86400;
    let seconds_into_day = epoch_secs % 86400;
    let hours = seconds_into_day / 3600;
    let minutes = (seconds_into_day % 3600) / 60;
    
    let year = 1970 + (days / 365) as u32;
    let day_of_year = (days % 365) as u32;
    let month = (day_of_year / 30) + 1;
    let day = (day_of_year % 30) + 1;

    format!("{:04}-{:02}-{:02} {:02}:{:02}", year, month, day, hours, minutes)
}

async fn handle_download_file(
    AxumPath(filename): AxumPath<String>,
    AxumState(state): AxumState<AppState>,
) -> Response {
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return (StatusCode::BAD_REQUEST, "非法文件路径").into_response();
    }

    let share_dir = state.share_dir.lock().unwrap().clone();
    let file_path = share_dir.join(&filename);

    if !file_path.exists() || !file_path.is_file() {
        return (StatusCode::NOT_FOUND, "文件不存在").into_response();
    }

    let file_bytes = match fs::read(&file_path) {
        Ok(b) => b,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "无法读取文件").into_response(),
    };

    let encoded_filename = urlencoding_encode(&filename);
    let disposition = format!("attachment; filename=\"{}\"; filename*=UTF-8''{}", encoded_filename, encoded_filename);

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_DISPOSITION, disposition)
        .body(axum::body::Body::from(file_bytes))
        .unwrap_or_else(|_| (StatusCode::INTERNAL_SERVER_ERROR, "发送文件失败").into_response())
}

fn urlencoding_encode(s: &str) -> String {
    let mut result = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => result.push(b as char),
            _ => result.push_str(&format!("%{:02X}", b)),
        }
    }
    result
}

async fn handle_upload_file(
    AxumState(state): AxumState<AppState>,
    mut multipart: Multipart,
) -> Response {
    let mut uploaded_count = 0;

    let share_dir = state.share_dir.lock().unwrap().clone();

    while let Ok(Some(field)) = multipart.next_field().await {
        let raw_filename = match field.file_name() {
            Some(name) => name.to_string(),
            None => continue,
        };

        if raw_filename.trim().is_empty() {
            continue;
        }

        let safe_name = Path::new(&raw_filename)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "upload_file".to_string());

        let bytes = match field.bytes().await {
            Ok(b) => b,
            Err(_) => continue,
        };

        let file_size = bytes.len() as u64;

        let target_path = get_unique_filepath(&share_dir, &safe_name);
        let saved_name = target_path.file_name().unwrap_or_default().to_string_lossy().to_string();

        if fs::write(&target_path, &bytes).is_ok() {
            uploaded_count += 1;
            
            let now_secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let time_str = chrono_format_time(now_secs);

            state.upload_history.lock().unwrap().insert(0, UploadedFileInfo {
                filename: saved_name,
                size: file_size,
                time: time_str,
            });
        }
    }

    if uploaded_count > 0 {
        let resp = serde_json::json!({
            "success": true,
            "message": format!("成功上传 {} 个文件", uploaded_count)
        });
        (StatusCode::OK, axum::Json(resp)).into_response()
    } else {
        let resp = serde_json::json!({
            "success": false,
            "message": "未能识别有效的上传文件"
        });
        (StatusCode::BAD_REQUEST, axum::Json(resp)).into_response()
    }
}

fn get_unique_filepath(dir: &Path, filename: &str) -> PathBuf {
    let mut path = dir.join(filename);
    if !path.exists() {
        return path;
    }

    let file_path = Path::new(filename);
    let stem = file_path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = file_path.extension().and_then(|e| e.to_str()).map(|e| format!(".{}", e)).unwrap_or_default();

    let mut counter = 1;
    loop {
        let new_name = format!("{} ({}){}", stem, counter, ext);
        path = dir.join(&new_name);
        if !path.exists() {
            return path;
        }
        counter += 1;
    }
}

const MOBILE_INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
    <title>局域网极速互传 - Toolkit</title>
    <style>
        :root {
            --primary: #4f46e5;
            --primary-hover: #4338ca;
            --bg: #f8fafc;
            --card-bg: #ffffff;
            --text-main: #0f172a;
            --text-sub: #64748b;
            --border: #e2e8f0;
            --success: #10b981;
        }
        * { box-sizing: border-box; margin: 0; padding: 0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; -webkit-tap-highlight-color: transparent; }
        body { background: var(--bg); color: var(--text-main); padding-bottom: 40px; }
        .header { background: linear-gradient(135deg, #4f46e5, #6366f1); color: #fff; padding: 24px 20px 20px; text-align: center; border-bottom-left-radius: 24px; border-bottom-right-radius: 24px; box-shadow: 0 10px 25px -5px rgba(79, 70, 229, 0.3); }
        .header h1 { font-size: 20px; font-weight: 700; margin-bottom: 6px; display: flex; align-items: center; justify-content: center; gap: 8px; }
        .header p { font-size: 13px; opacity: 0.9; font-weight: 400; }
        .tabs { display: flex; margin: 16px 20px; background: #e2e8f0; padding: 4px; border-radius: 14px; }
        .tab-btn { flex: 1; padding: 10px 0; border: none; background: transparent; font-size: 14px; font-weight: 600; color: var(--text-sub); border-radius: 10px; cursor: pointer; transition: all 0.2s; }
        .tab-btn.active { background: #fff; color: var(--primary); box-shadow: 0 2px 8px rgba(0,0,0,0.08); }
        .content { padding: 0 20px; }
        .card { background: var(--card-bg); border-radius: 18px; padding: 20px; border: 1px solid var(--border); box-shadow: 0 4px 12px rgba(0,0,0,0.03); margin-bottom: 16px; }
        
        /* Upload styling */
        .upload-area { border: 2px dashed #a5b4fc; background: #f5f7ff; border-radius: 16px; padding: 32px 16px; text-align: center; cursor: pointer; transition: border-color 0.2s; position: relative; }
        .upload-area.dragover { border-color: var(--primary); background: #e0e7ff; }
        .upload-icon { font-size: 40px; margin-bottom: 10px; }
        .upload-title { font-size: 15px; font-weight: 600; color: var(--primary); margin-bottom: 4px; }
        .upload-desc { font-size: 12px; color: var(--text-sub); }
        #file-input { display: none; }
        .btn { display: inline-flex; align-items: center; justify-content: center; gap: 6px; width: 100%; padding: 12px; background: var(--primary); color: #fff; border: none; border-radius: 12px; font-size: 15px; font-weight: 600; cursor: pointer; margin-top: 14px; }
        .btn:disabled { opacity: 0.6; cursor: not-allowed; }

        /* Progress */
        .progress-box { margin-top: 14px; display: none; }
        .progress-bar-bg { height: 8px; background: #e2e8f0; border-radius: 4px; overflow: hidden; }
        .progress-bar-fill { height: 100%; width: 0%; background: var(--primary); transition: width 0.1s; }
        .progress-status { font-size: 12px; color: var(--text-sub); margin-top: 6px; text-align: right; }

        /* File List */
        .file-list { display: flex; flex-direction: column; gap: 10px; }
        .file-item { display: flex; align-items: center; justify-content: space-between; padding: 12px 14px; background: #f8fafc; border-radius: 12px; border: 1px solid #edf2f7; }
        .file-info { display: flex; align-items: center; gap: 12px; overflow: hidden; }
        .file-icon { font-size: 24px; flex-shrink: 0; }
        .file-details { overflow: hidden; }
        .file-name { font-size: 14px; font-weight: 600; color: var(--text-main); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
        .file-meta { font-size: 12px; color: var(--text-sub); margin-top: 2px; }
        .dl-btn { flex-shrink: 0; background: #e0e7ff; color: var(--primary); border: none; padding: 8px 14px; border-radius: 8px; font-size: 13px; font-weight: 600; cursor: pointer; text-decoration: none; }
        .dl-btn:active { background: #c7d2fe; }
        .empty-tips { text-align: center; color: var(--text-sub); padding: 30px 0; font-size: 14px; }
        .toast { position: fixed; bottom: 20px; left: 50%; transform: translateX(-50%); background: rgba(15, 23, 42, 0.9); color: #fff; padding: 10px 20px; border-radius: 20px; font-size: 13px; font-weight: 500; display: none; z-index: 99; box-shadow: 0 4px 12px rgba(0,0,0,0.15); }
    </style>
</head>
<body>
    <div class="header">
        <h1>📱 局域网文件互传</h1>
        <p id="pc-name">已连接到电脑端服务</p>
    </div>

    <div class="tabs">
        <button class="tab-btn active" onclick="switchTab('download')">📥 电脑文件下载</button>
        <button class="tab-btn" onclick="switchTab('upload')">📤 上传文件到电脑</button>
    </div>

    <div class="content">
        <!-- Download Section -->
        <div id="sec-download" class="card">
            <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:14px;">
                <h3 style="font-size:15px;">电脑共享文件列表</h3>
                <button onclick="loadFileList()" style="background:none; border:none; color:var(--primary); font-size:13px; font-weight:600; cursor:pointer;">刷新 🔄</button>
            </div>
            <div id="file-container" class="file-list">
                <div class="empty-tips">加载中...</div>
            </div>
        </div>

        <!-- Upload Section -->
        <div id="sec-upload" class="card" style="display:none;">
            <h3 style="font-size:15px; margin-bottom:14px;">发送照片/文件到电脑</h3>
            <div class="upload-area" onclick="document.getElementById('file-input').click()">
                <div class="upload-icon">📁</div>
                <div class="upload-title">点击选择或拖拽文件</div>
                <div class="upload-desc">支持图片、视频、文档、压缩包等</div>
                <input type="file" id="file-input" multiple onchange="onFileSelected(this.files)">
            </div>

            <div id="selected-info" style="margin-top:12px; font-size:13px; color:var(--text-sub); display:none;"></div>

            <button id="upload-btn" class="btn" style="display:none;" onclick="startUpload()">开始上传 🚀</button>

            <div id="progress-box" class="progress-box">
                <div class="progress-bar-bg">
                    <div id="progress-fill" class="progress-bar-fill"></div>
                </div>
                <div id="progress-text" class="progress-status">准备上传...</div>
            </div>
        </div>
    </div>

    <div id="toast" class="toast"></div>

    <script>
        let selectedFiles = [];

        function showToast(msg) {
            const toast = document.getElementById('toast');
            toast.innerText = msg;
            toast.style.display = 'block';
            setTimeout(() => { toast.style.display = 'none'; }, 3000);
        }

        function switchTab(tab) {
            document.querySelectorAll('.tab-btn').forEach(btn => btn.classList.remove('active'));
            if (tab === 'download') {
                document.querySelectorAll('.tab-btn')[0].classList.add('active');
                document.getElementById('sec-download').style.display = 'block';
                document.getElementById('sec-upload').style.display = 'none';
                loadFileList();
            } else {
                document.querySelectorAll('.tab-btn')[1].classList.add('active');
                document.getElementById('sec-download').style.display = 'none';
                document.getElementById('sec-upload').style.display = 'block';
            }
        }

        function formatSize(bytes) {
            if (bytes === 0) return '0 B';
            const k = 1024;
            const sizes = ['B', 'KB', 'MB', 'GB'];
            const i = Math.floor(Math.log(bytes) / Math.log(k));
            return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
        }

        function getFileIcon(name) {
            const ext = name.split('.').pop().toLowerCase();
            if (['jpg', 'jpeg', 'png', 'gif', 'webp', 'heic'].includes(ext)) return '🖼️';
            if (['mp4', 'mov', 'avi', 'mkv'].includes(ext)) return '🎥';
            if (['mp3', 'wav', 'flac'].includes(ext)) return '🎵';
            if (['pdf', 'doc', 'docx', 'txt'].includes(ext)) return '📄';
            if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext)) return '📦';
            return '📄';
        }

        async function loadDeviceInfo() {
            try {
                const res = await fetch('/api/info');
                const data = await res.json();
                if (data.device_name) {
                    document.getElementById('pc-name').innerText = '已连接电脑: ' + data.device_name;
                }
            } catch(e) {}
        }

        async function loadFileList() {
            const container = document.getElementById('file-container');
            try {
                const res = await fetch('/api/files');
                const files = await res.json();
                if (!files || files.length === 0) {
                    container.innerHTML = '<div class="empty-tips">电脑共享目录暂无文件</div>';
                    return;
                }
                container.innerHTML = files.map(f => `
                    <div class="file-item">
                        <div class="file-info">
                            <span class="file-icon">${f.is_dir ? '📁' : getFileIcon(f.name)}</span>
                            <div class="file-details">
                                <div class="file-name" title="${f.name}">${f.name}</div>
                                <div class="file-meta">${f.is_dir ? '文件夹' : formatSize(f.size)} • ${f.mod_time}</div>
                            </div>
                        </div>
                        ${!f.is_dir ? `<a class="dl-btn" href="/api/download/${encodeURIComponent(f.name)}" download>下载</a>` : ''}
                    </div>
                `).join('');
            } catch (e) {
                container.innerHTML = '<div class="empty-tips">获取文件列表失败，请重试</div>';
            }
        }

        function onFileSelected(files) {
            if (!files || files.length === 0) return;
            selectedFiles = Array.from(files);
            const totalSize = selectedFiles.reduce((acc, cur) => acc + cur.size, 0);
            
            const info = document.getElementById('selected-info');
            info.innerText = `已选择 ${selectedFiles.length} 个文件，共 ${formatSize(totalSize)}`;
            info.style.display = 'block';
            document.getElementById('upload-btn').style.display = 'inline-flex';
        }

        async function startUpload() {
            if (selectedFiles.length === 0) return;
            const btn = document.getElementById('upload-btn');
            const progressBox = document.getElementById('progress-box');
            const progressFill = document.getElementById('progress-fill');
            const progressText = document.getElementById('progress-text');

            btn.disabled = true;
            progressBox.style.display = 'block';
            progressFill.style.width = '10%';
            progressText.innerText = '正在准备发送...';

            const formData = new FormData();
            selectedFiles.forEach(f => formData.append('files', f));

            const xhr = new XMLHttpRequest();
            xhr.open('POST', '/api/upload', true);

            xhr.upload.onprogress = (e) => {
                if (e.lengthComputable) {
                    const percent = Math.round((e.loaded / e.total) * 100);
                    progressFill.style.width = percent + '%';
                    progressText.innerText = `已传输 ${percent}% (${formatSize(e.loaded)} / ${formatSize(e.total)})`;
                }
            };

            xhr.onload = () => {
                btn.disabled = false;
                if (xhr.status === 200) {
                    progressFill.style.width = '100%';
                    progressText.innerText = '🎉 上传完成！文件已保存到电脑';
                    showToast('上传成功！');
                    selectedFiles = [];
                    document.getElementById('file-input').value = '';
                    document.getElementById('selected-info').style.display = 'none';
                    btn.style.display = 'none';
                } else {
                    progressText.innerText = '❌ 上传失败，请稍后重试';
                    showToast('上传失败');
                }
            };

            xhr.onerror = () => {
                btn.disabled = false;
                progressText.innerText = '❌ 网络连接错误';
                showToast('网络连接错误');
            };

            xhr.send(formData);
        }

        loadDeviceInfo();
        loadFileList();
    </script>
</body>
</html>
"#;
