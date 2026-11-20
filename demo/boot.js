import init from "./aikyatchi-demo.js";

try {
  await init({ module_or_path: new URL("./aikyatchi-demo_bg.wasm", import.meta.url) });
} catch (error) {
  const message = document.createElement("p");
  message.setAttribute("role", "alert");
  message.textContent = "The component demo could not load. Serve this directory over HTTP and reload.";
  document.body.append(message);
  console.error(error);
}
