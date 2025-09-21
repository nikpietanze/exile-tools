#!/bin/bash

# Development script for Exile Tools
# Handles common environment setup for different Linux configurations

echo "🚀 Starting Exile Tools development server..."

# Detect desktop environment
if [ "$XDG_CURRENT_DESKTOP" = "Hyprland" ] || [ "$HYPRLAND_INSTANCE_SIGNATURE" != "" ]; then
    echo "🔧 Detected Hyprland - Setting up Wayland environment"
    export WEBKIT_DISABLE_DMABUF_RENDERER=1
    export GDK_BACKEND=wayland
    export QT_QPA_PLATFORM=wayland
elif [ "$XDG_SESSION_TYPE" = "wayland" ]; then
    echo "🔧 Detected Wayland - Using X11 backend for compatibility"
    export GDK_BACKEND=x11
    export QT_QPA_PLATFORM=xcb
else
    echo "🔧 Detected X11 environment"
fi

# Check for required dependencies
if ! command -v bun &> /dev/null; then
    echo "❌ Bun is required but not installed"
    echo "   Install from: https://bun.sh/"
    exit 1
fi

if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo is required but not installed"
    echo "   Install from: https://rustup.rs/"
    exit 1
fi

# Install dependencies if needed
if [ ! -d "node_modules" ]; then
    echo "📦 Installing dependencies with Bun..."
    bun install
fi

# Start the development server
echo "🎯 Starting Tauri development server with Bun..."
bun run tauri:dev