import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import { resolve } from "path";

export default defineConfig(async () => ({
    plugins: [vue()],

    // Vite options tailored for Tauri development
    clearScreen: false,

    // Development server configuration
    server: {
        port: 1420,
        strictPort: true,
        watch: {
            // Tell vite to ignore watching `src-tauri`
            ignored: ["**/src-tauri/**"],
        },
    },

    // Build configuration
    build: {
        // Tauri supports es2021
        target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari13",
        // Don't minify for debug builds
        minify: !process.env.TAURI_ENV_DEBUG ? "esbuild" : false,
        // Produce sourcemaps for debug builds
        sourcemap: !!process.env.TAURI_ENV_DEBUG,
        // Output directory
        outDir: "dist",
        emptyOutDir: true,
    },

    // Path resolution
    resolve: {
        alias: {
            "@": resolve(__dirname, "src"),
            "@/components": resolve(__dirname, "src/components"),
            "@/stores": resolve(__dirname, "src/stores"),
            "@/utils": resolve(__dirname, "src/utils"),
            "@/views": resolve(__dirname, "src/views"),
            "@/lib": resolve(__dirname, "src/lib"),
        },
    },

    // Environment variables
    envPrefix: ["VITE_", "TAURI_ENV_"],
}));
