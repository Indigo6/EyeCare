import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  build: {
    outDir: "dist",
    target: ["es2020", "chrome105", "safari15"],
    minify: "esbuild",
    sourcemap: false,
  },
});
