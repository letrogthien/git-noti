import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import { ToastOverlay } from "./components/ToastOverlay";
import "./index.css";

const params = new URLSearchParams(window.location.search);
const isToastWindow = params.get("window") === "toast";

if (isToastWindow) {
  document.documentElement.classList.add("toast-window");
  document.body.classList.add("toast-window");
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {isToastWindow ? <ToastOverlay /> : <App />}
  </React.StrictMode>
);
