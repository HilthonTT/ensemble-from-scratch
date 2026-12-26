import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  clearScreen: false, // keep the errors of the Rust side visible
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
});
