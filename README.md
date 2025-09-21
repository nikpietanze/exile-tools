# Exile Tools

A native, cross-platform toolset for Path of Exile 2, built with Tauri (Rust + Web technologies).

## Overview

Exile Tools is a complete rewrite of trading and utility tools for Path of Exile 2, designed from the ground up to work
perfectly on Linux (especially Wayland/tiling window managers) while maintaining excellent performance on Windows and
macOS.

### Key Features

- **Native Overlays**: True overlay support on all platforms, including Wayland
- **Price Checking**: Real-time item price analysis using official trade APIs
- **Cross-Platform**: Native performance on Linux, Windows, and macOS
- **Lightweight**: ~10MB binary size, <100MB memory usage
- **Extensible**: Plugin architecture for additional tools and features

## Architecture

- **Backend**: Rust (Tauri) - handles native system integration, overlays, APIs
- **Frontend**: Vue 3 + TypeScript + Tailwind CSS - modern web UI in native wrapper
- **Overlay**: Native implementations per platform (Layer Shell on Wayland, Win32 on Windows, etc.)

## Development Setup

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (18+ recommended)
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites)

### Quick Start

```bash
# Clone the repository
git clone https://github.com/your-org/exile-tools.git
cd exile-tools

# Install dependencies
npm install

# Start development server
npm run tauri dev
```

## Project Structure

```
exile-tools/
├── src-tauri/          # Rust backend (Tauri app)
│   ├── src/            # Rust source code
│   ├── Cargo.toml      # Rust dependencies
│   └── tauri.conf.json # Tauri configuration
├── src/                # Frontend source (Vue 3 + TS)
│   ├── components/     # Vue components
│   ├── views/          # Page components
│   ├── stores/         # State management
│   └── utils/          # Utility functions
├── public/             # Static assets
├── docs/               # Documentation
└── scripts/            # Build and utility scripts
```

## Platform Support

| Platform        | Status     | Notes                                |
| --------------- | ---------- | ------------------------------------ |
| Linux (Wayland) | ✅ Planned | Primary focus - Layer Shell overlays |
| Linux (X11)     | ✅ Planned | Full X11 support                     |
| Windows 10/11   | ✅ Planned | Native Win32 overlays                |
| macOS           | ✅ Planned | Native Cocoa overlays                |

## Contributing

This project is currently in initial development. Contribution guidelines will be available once the core architecture
is established.

## License

TBD - Will be determined based on upstream dependencies and community needs.

## Acknowledgments

- [Exiled Exchange 2](https://github.com/Kvan7/Exiled-Exchange-2) - Inspiration and feature reference
- [Awakened PoE Trade](https://github.com/SnosMe/awakened-poe-trade) - Original concept
- [Tauri](https://tauri.app/) - Native app framework
- Path of Exile 2 community for feedback and testing
