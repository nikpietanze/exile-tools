# System Requirements

## Development Prerequisites

### All Platforms
- **Rust**: Latest stable (installed via [rustup](https://rustup.rs/))
- **Node.js**: 18+ (for frontend development)
- **Tauri CLI**: `cargo install tauri-cli`

### Linux Dependencies

#### Arch Linux
```bash
sudo pacman -S webkit2gtk-4.1 libayatana-appindicator3
```

#### Ubuntu/Debian
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev
```

#### Fedora/CentOS
```bash
sudo dnf install webkit2gtk4.1-devel libayatana-appindicator3-devel
```

#### Other Linux Distributions
- **WebKit2GTK 4.1**: Required for Tauri's WebView
- **libayatana-appindicator3**: Required for system tray functionality

### Windows Dependencies
- **Visual Studio Build Tools** or **Visual Studio** with C++ desktop development workload
- **WebView2**: Usually pre-installed on Windows 10/11

### macOS Dependencies
- **Xcode Command Line Tools**: `xcode-select --install`
- **macOS 10.13+**: Required for Tauri applications

## Runtime Requirements

### Supported Operating Systems

#### Linux
- **Wayland Compositors**: Hyprland, GNOME, KDE Plasma 6+, Sway
- **X11 Window Managers**: i3, bspwm, Xfce, GNOME (X11), KDE (X11)
- **Distributions**: Arch, Ubuntu 20.04+, Fedora 35+, Debian 11+

#### Windows
- **Windows 10** (1903 or later)
- **Windows 11** (all versions)

#### macOS
- **macOS 10.13** or later
- **Intel and Apple Silicon** supported

## Performance Requirements

### Minimum
- **RAM**: 100MB available memory
- **Disk**: 50MB free space
- **CPU**: Any 64-bit processor

### Recommended
- **RAM**: 200MB available memory
- **Disk**: 100MB free space for user data and configs
- **Network**: Internet connection for trade API access

## Development System Requirements

### Minimum Development Setup
- **RAM**: 4GB (for Rust compilation)
- **Disk**: 2GB free space (for Rust toolchain and dependencies)
- **CPU**: Multi-core recommended (Rust compilation can be slow)

### Recommended Development Setup
- **RAM**: 8GB+ (faster compilation)
- **Disk**: 5GB+ free space
- **SSD**: Strongly recommended for compilation speed

## Known Issues

### Linux
- **AppImage execution**: May require `chmod +x` on some distributions
- **Wayland**: Some compositors may require specific window rules
- **X11**: Overlay positioning may need window manager configuration

### Windows
- **Antivirus**: May flag the application during development
- **UAC**: Application runs with standard user privileges

### macOS
- **Gatekeeper**: Unsigned builds may require manual permission
- **Accessibility**: Global shortcuts may require accessibility permissions

## Troubleshooting

### "webkit2gtk not found" Error
Install the WebKit2GTK development package for your distribution (see Linux Dependencies above).

### "Permission denied" Errors
- **Linux**: Ensure proper file permissions for config directory
- **macOS**: Grant accessibility permissions in System Preferences
- **Windows**: Run as administrator if needed (not recommended for normal use)

### Compilation Errors
- **Rust**: Ensure latest stable Rust version
- **Node.js**: Clear `node_modules` and reinstall dependencies
- **System**: Update system packages and development tools