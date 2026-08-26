use std::process::Command;
use std::os::windows::process::CommandExt;
use std::net::TcpStream;
use std::time::Duration;
use winreg::enums::*;
use winreg::RegKey;
use serde::{Serialize, Deserialize};
use tauri::{Emitter, Manager};
use std::sync::Mutex;

struct PingState(Mutex<Option<u32>>);

#[tauri::command]
async fn ping_host(host: String, app_handle: tauri::AppHandle) -> Result<(), String> {
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    
    tauri::async_runtime::spawn_blocking(move || {
        let mut child = Command::new("ping")
            .arg("-n")
            .arg("10") // Change to 10 for longer test
            .arg(&host)
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;

        // Store PID in state
        if let Some(state) = app_handle.try_state::<PingState>() {
            *state.0.lock().unwrap() = Some(child.id());
        }

        let stdout = child.stdout.take().unwrap();
        let mut reader = std::io::BufReader::new(stdout);
        let mut buf = Vec::new();
        while let Ok(n) = std::io::BufRead::read_until(&mut reader, b'\n', &mut buf) {
            if n == 0 { break; }
            let (decoded, _, _) = encoding_rs::GBK.decode(&buf);
            let _ = app_handle.emit("ping-output", decoded.into_owned());
            buf.clear();
        }
        
        
        let _ = child.wait();
        if let Some(state) = app_handle.try_state::<PingState>() {
            *state.0.lock().unwrap() = None;
        }
        Ok::<(), String>(())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn stop_ping(app_handle: tauri::AppHandle) {
    if let Some(state) = app_handle.try_state::<PingState>() {
        if let Some(pid) = *state.0.lock().unwrap() {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let _ = Command::new("taskkill")
                .args(["/F", "/PID", &pid.to_string(), "/T"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        *state.0.lock().unwrap() = None;
    }
}

#[tauri::command]
async fn check_port(host: String, port: u16) -> Result<bool, String> {
    let addr = format!("{}:{}", host, port);
    // Note: addr.parse() expects a SocketAddr, but host could be a domain.
    // TcpStream::connect accepts ToSocketAddrs trait which works with String.
    match TcpStream::connect_timeout(&std::net::ToSocketAddrs::to_socket_addrs(&addr).map_err(|e| e.to_string())?.next().ok_or("Cannot resolve host")?, Duration::from_secs(3)) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[derive(Serialize, Deserialize)]
pub struct EnvVar {
    pub key: String,
    pub value: String,
}

#[tauri::command]
fn get_user_env_vars() -> Result<Vec<EnvVar>, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu.open_subkey("Environment").map_err(|e| e.to_string())?;
    
    let mut vars = Vec::new();
    for value in env_key.enum_values().filter_map(|v| v.ok()) {
        vars.push(EnvVar {
            key: value.0,
            value: value.1.to_string(),
        });
    }
    Ok(vars)
}

#[tauri::command]
fn set_user_env_var(key: &str, value: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu.open_subkey_with_flags("Environment", KEY_WRITE).map_err(|e| e.to_string())?;
    env_key.set_value(key, &value.to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn delete_user_env_var(key: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu.open_subkey_with_flags("Environment", KEY_WRITE).map_err(|e| e.to_string())?;
    env_key.delete_value(key).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PluginInfo {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
    pub main: String,
}

fn get_plugins_dir(app_handle: &tauri::AppHandle) -> std::path::PathBuf {
    // 1. Check next to executable first (portable mode)
    if let Ok(mut exe_dir) = std::env::current_exe() {
        let _ = exe_dir.pop();
        let portable_dir = exe_dir.join("plugins");
        if portable_dir.exists() {
            return portable_dir;
        }
    }

    // 2. Check if we are in development mode (fallback to project folders)
    let dev_dir = std::env::current_dir().unwrap_or_default().join("plugins");
    if dev_dir.exists() {
        return dev_dir;
    }
    let mut dev_parent = std::env::current_dir().unwrap_or_default();
    let _ = dev_parent.pop();
    let dev_parent_plugins = dev_parent.join("plugins");
    if dev_parent_plugins.exists() {
        return dev_parent_plugins;
    }

    // 3. Default to User AppData directory (writable, standard for installed apps)
    if let Ok(app_data) = app_handle.path().app_data_dir() {
        return app_data.join("plugins");
    }

    // Ultimate fallback next to exe
    if let Ok(mut exe_dir) = std::env::current_exe() {
        let _ = exe_dir.pop();
        exe_dir.join("plugins")
    } else {
        std::path::PathBuf::from("plugins")
    }
}

fn init_default_plugins(app_handle: &tauri::AppHandle) {
    let plugins_dir = get_plugins_dir(app_handle);
    
    // Create the plugins directory if it does not exist
    if !plugins_dir.exists() {
        let _ = std::fs::create_dir_all(&plugins_dir);
    }
    
    let ts_dir = plugins_dir.join("timestamp-converter");
    if !ts_dir.exists() {
        let _ = std::fs::create_dir_all(&ts_dir);
    }
    
    let manifest_path = ts_dir.join("manifest.json");
    if !manifest_path.exists() {
        let manifest_content = include_str!("../../plugins/timestamp-converter/manifest.json");
        let _ = std::fs::write(manifest_path, manifest_content);
    }
    
    let html_path = ts_dir.join("index.html");
    if !html_path.exists() {
        let html_content = include_str!("../../plugins/timestamp-converter/index.html");
        let _ = std::fs::write(html_path, html_content);
    }
}

#[tauri::command]
fn scan_plugins(app_handle: tauri::AppHandle) -> Result<Vec<PluginInfo>, String> {
    let mut plugins = Vec::new();
    let plugins_dir = get_plugins_dir(&app_handle);

    if plugins_dir.exists() && plugins_dir.is_dir() {
        if let Ok(entries) = std::fs::read_dir(plugins_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let manifest_path = path.join("manifest.json");
                    if manifest_path.exists() {
                        if let Ok(content) = std::fs::read_to_string(&manifest_path) {
                            if let Ok(mut info) = serde_json::from_str::<PluginInfo>(&content) {
                                info.id = entry.file_name().to_string_lossy().to_string();
                                plugins.push(info);
                            }
                        }
                    }
                }
            }
        }
    }
    
    Ok(plugins)
}

#[tauri::command]
fn read_plugin_html(app_handle: tauri::AppHandle, plugin_id: String, main_file: String) -> Result<String, String> {
    if plugin_id.contains("..") || main_file.contains("..") {
        return Err("非法的文件路径".to_string());
    }
    
    let plugins_dir = get_plugins_dir(&app_handle);
    let file_path = plugins_dir.join(plugin_id).join(main_file);
    std::fs::read_to_string(file_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_plugins_folder(app_handle: tauri::AppHandle) -> Result<(), String> {
    let plugins_dir = get_plugins_dir(&app_handle);
    
    if !plugins_dir.exists() {
        std::fs::create_dir_all(&plugins_dir).map_err(|e| e.to_string())?;
    }
    
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    Command::new("explorer")
        .arg(&plugins_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

#[derive(Serialize)]
struct CurlResult {
    stdout: String,
    stderr: String,
    status: i32,
}

#[tauri::command]
async fn execute_curl(args: Vec<String>) -> Result<CurlResult, String> {
    use std::process::Command;
    use std::os::windows::process::CommandExt;

    let mut cmd = Command::new("curl");
    cmd.args(&args);
    
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().map_err(|e| format!("执行 curl 失败: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let status = output.status.code().unwrap_or(-1);

    Ok(CurlResult {
        stdout,
        stderr,
        status,
    })
}

pub mod lan_share;
use lan_share::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    println!("--- STARTING TAURI APP ---");
    tauri::Builder::default()
        .manage(PingState(Mutex::new(None)))
        .manage(LanShareState::new())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            init_default_plugins(app.handle());
            Ok(())
        })
        .register_uri_scheme_protocol("toolkit-plugin", |app, request| {
            let path_str = request.uri().path();
            println!("Plugin request path: {}", path_str);
            let path = path_str.trim_start_matches('/');
            
            let plugins_dir = get_plugins_dir(app.app_handle());
            let file_path = plugins_dir.join(path);
            println!("Plugin reading file: {:?}", file_path);
            
            if let Ok(content) = std::fs::read(&file_path) {
                let mime_type = match file_path.extension().and_then(|s| s.to_str()) {
                    Some("html") => "text/html",
                    Some("js") => "text/javascript",
                    Some("css") => "text/css",
                    Some("json") => "application/json",
                    Some("png") => "image/png",
                    Some("jpg") | Some("jpeg") => "image/jpeg",
                    Some("svg") => "image/svg+xml",
                    _ => "application/octet-stream",
                };
                
                tauri::http::Response::builder()
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Content-Type", mime_type)
                    .body(content)
                    .unwrap_or_else(|_| tauri::http::Response::builder().status(500).body(Vec::new()).unwrap())
            } else {
                tauri::http::Response::builder()
                    .status(404)
                    .body(Vec::new())
                    .unwrap_or_else(|_| tauri::http::Response::builder().status(500).body(Vec::new()).unwrap())
            }
        })
        .invoke_handler(tauri::generate_handler![
            ping_host,
            stop_ping,
            check_port,
            get_user_env_vars,
            set_user_env_var,
            delete_user_env_var,
            scan_plugins,
            open_plugins_folder,
            read_plugin_html,
            execute_curl,
            start_lan_share_server,
            stop_lan_share_server,
            get_lan_share_status,
            get_lan_ips,
            open_lan_share_dir,
            get_upload_history
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

