import { createApp } from "vue";
import "./index.css";
import App from "./App.vue";

// Disable right-click context menu
document.addEventListener('contextmenu', (e) => e.preventDefault());

createApp(App).mount("#app");

