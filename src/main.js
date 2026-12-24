// Vanilla JS, zero dependencies, no bundler. Tauri injects the bridge
// because `withGlobalTauri` is on in tauri.conf.json.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const app = document.getElementById("app");
const status = document.getElementById("status");
const reply = document.getElementById("reply");
const form = document.getElementById("ask-form");
const prompt = document.getElementById("prompt");

const STATUS_TEXT = {
  idle: "Hi! Ask me something.",
  listening: "Listening…",
  thinking: "Thinking…",
  speaking: "Speaking…",
};

listen("clippy://state", (event) => {
  app.dataset.state = event.payload;
  status.textContent = STATUS_TEXT[event.payload] || event.payload;
});
listen("clippy://reset", () => { reply.textContent = ""; });
listen("clippy://token", (event) => { reply.textContent += event.payload; });
listen("clippy://done", () => { prompt.focus(); });

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const text = prompt.value.trim();
  if (!text) return;
  prompt.value = "";
  reply.textContent = "";
  invoke("ask", { prompt: text });
});

document.getElementById("close").addEventListener("click", () => {
  invoke("hide_window");
});

prompt.focus();
