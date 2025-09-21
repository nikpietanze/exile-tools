# Development Guide

## Project Setup

This is a Tauri application with a modern web frontend. The project uses:

- **Tauri**: Rust-based native app framework
- **Vue 3**: Progressive JavaScript framework with Composition API
- **TypeScript**: Type-safe JavaScript
- **Tailwind CSS**: Utility-first CSS framework
- **Vite**: Fast build tool and dev server

## Architecture Overview

```
┌─────────────────┐    ┌─────────────────┐
│   Frontend      │    │    Backend      │
│   (Vue 3 + TS)  │◄──►│   (Rust/Tauri)  │
│                 │    │                 │
│ - UI Components │    │ - Native APIs   │
│ - State Mgmt    │    │ - System Access │
│ - Web APIs      │    │ - File I/O      │
└─────────────────┘    └─────────────────┘
        │                       │
        └───────┬───────────────┘
                │
        ┌─────────────────┐
        │  Native OS APIs │
        │                 │
        │ - Window Mgmt   │
        │ - Global Input  │
        │ - Clipboard     │
        │ - Overlays      │
        └─────────────────┘
```

## Development Workflow

### First Time Setup

1. **Install Rust**: https://rustup.rs/
2. **Install Node.js**: https://nodejs.org/ (18+ recommended)
3. **Install Tauri CLI**:
    ```bash
    npm install -g @tauri-apps/cli
    ```

### Daily Development

```bash
# Install dependencies (first time or after package.json changes)
npm install

# Start development server (hot reload for both frontend and backend)
npm run tauri dev

# Build for production
npm run tauri build

# Run tests
npm run test
cargo test  # Rust tests
```

## Project Structure

```
exile-tools/
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Application entry point
│   │   ├── commands.rs     # Tauri commands (frontend→backend API)
│   │   ├── overlay/        # Native overlay implementations
│   │   ├── clipboard/      # Clipboard monitoring
│   │   ├── shortcuts/      # Global shortcuts
│   │   └── config/         # Configuration management
│   ├── Cargo.toml          # Rust dependencies
│   └── tauri.conf.json     # Tauri configuration
├── src/                    # Vue 3 frontend
│   ├── main.ts             # Vue app entry point
│   ├── App.vue             # Root component
│   ├── components/         # Reusable Vue components
│   ├── views/              # Page-level components
│   ├── stores/             # Pinia state management
│   ├── utils/              # Utility functions
│   └── assets/             # Static assets
├── public/                 # Public static files
└── docs/                   # Documentation
```

## Key Development Concepts

### Tauri Commands

Communication between frontend and backend uses Tauri commands:

```rust
// src-tauri/src/commands.rs
#[tauri::command]
async fn parse_item_text(text: String) -> Result<ParsedItem, String> {
    // Rust implementation
}
```

```typescript
// src/utils/tauri.ts
import { invoke } from "@tauri-apps/api/tauri";

export async function parseItemText(text: string): Promise<ParsedItem> {
    return await invoke("parse_item_text", { text });
}
```

### State Management

Uses Pinia for Vue 3 state management:

```typescript
// src/stores/items.ts
import { defineStore } from "pinia";

export const useItemStore = defineStore("items", () => {
    const currentItem = ref<ParsedItem | null>(null);

    const setCurrentItem = (item: ParsedItem) => {
        currentItem.value = item;
    };

    return { currentItem, setCurrentItem };
});
```

## Platform-Specific Development

### Linux Development

For overlay development on Linux:

```bash
# Install required system dependencies (Ubuntu/Debian)
sudo apt install libwebkit2gtk-4.0-dev libgtk-3-dev libayatana-appindicator3-dev

# For Wayland overlay support
sudo apt install libgtk-layer-shell-dev

# Test on different environments
# - GNOME (Wayland)
# - KDE (Wayland)
# - Hyprland
# - i3 (X11)
```

### Windows Development

```bash
# Ensure you have Visual Studio Build Tools or Visual Studio
# with C++ desktop development workload installed

# Test on different Windows versions
# - Windows 10
# - Windows 11
```

### macOS Development

```bash
# Install Xcode Command Line Tools
xcode-select --install

# Test on different macOS versions
# - Intel Macs
# - Apple Silicon Macs
```

## Testing Strategy

### Unit Tests

- **Rust**: Standard `cargo test`
- **Frontend**: Vitest for Vue components

### Integration Tests

- Tauri command testing
- End-to-end overlay behavior

### Platform Testing

- Automated CI/CD for all platforms
- Manual testing on target systems

## Debugging

### Frontend Debugging

- Use browser dev tools (Chromium engine)
- Vue DevTools extension support

### Backend Debugging

- Standard Rust debugging with `println!` or `dbg!`
- Use `RUST_LOG=debug` for detailed logging

### Cross-Process Debugging

- Tauri provides excellent debugging between frontend/backend
- Use `console.log` in frontend, `println!` in backend

## Performance Considerations

### Bundle Size

- Frontend assets are bundled and optimized
- Rust binary is optimized for release builds

### Memory Usage

- Target: <100MB total memory usage
- Profile with system tools and Rust profilers

### Startup Time

- Target: <3 seconds from launch to usable
- Optimize critical path loading

## Common Issues

### Development Issues

1. **Port conflicts**: Tauri dev server uses random ports
2. **Rust compilation errors**: Check Rust version compatibility
3. **Frontend hot reload**: Restart dev server if broken

### Platform Issues

1. **Linux**: Permission issues with overlay/global shortcuts
2. **Windows**: Antivirus false positives during development
3. **macOS**: Code signing requirements for distribution

## Contributing

1. Follow conventional commits
2. Run tests before submitting PRs
3. Update documentation for new features
4. Test on your platform thoroughly

## Resources

- [Tauri Documentation](https://tauri.app/)
- [Vue 3 Documentation](https://vuejs.org/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [TypeScript Handbook](https://www.typescriptlang.org/docs/)
