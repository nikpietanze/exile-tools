# Exile Tools - Native Rebuild TODO List

## Project Overview

**Goal:** Rebuild Exiled Exchange 2 as a native Tauri application with full Linux/Wayland support **Timeline:** 3-4
months to feature parity **Architecture:** Tauri (Rust backend) + WebView (HTML/CSS/JS frontend)

---

## Phase 1: Project Foundation & Setup (Week 1-2)

### 1.1 Project Initialization

- [ ] **PROJ-001**: Create new `exile-tools` repository structure
    - Set up monorepo with separate frontend/backend directories
    - Initialize git repository with proper .gitignore
    - Set up basic README and project documentation
    - **Estimated**: 1 day
    - **Dependencies**: None
    - **Deliverable**: Working git repository with basic structure

- [ ] **PROJ-002**: Set up Tauri development environment
    - Install Rust toolchain and Tauri CLI
    - Create initial Tauri project structure
    - Configure Tauri.conf.json for multi-platform builds
    - Set up development scripts (dev, build, test)
    - **Estimated**: 1 day
    - **Dependencies**: PROJ-001
    - **Deliverable**: `cargo tauri dev` runs a hello-world app

- [ ] **PROJ-003**: Frontend tooling setup
    - Configure Vite + Vue 3 + TypeScript
    - Set up Tailwind CSS (matches EE2 styling)
    - Configure ESLint + Prettier for code quality
    - Set up component development environment
    - **Estimated**: 1 day
    - **Dependencies**: PROJ-002
    - **Deliverable**: Frontend dev server with hot reload

### 1.2 Build & CI Pipeline

- [ ] **PROJ-004**: Cross-platform build configuration
    - Configure GitHub Actions for Windows/Linux/macOS builds
    - Set up automated testing pipeline
    - Configure release artifact generation
    - **Estimated**: 2 days
    - **Dependencies**: PROJ-003
    - **Deliverable**: Automated builds for all platforms

- [ ] **PROJ-005**: Development tools and scripts
    - Create development documentation
    - Set up debugging configuration (VS Code + Rust Analyzer)
    - Create helper scripts for common tasks
    - **Estimated**: 1 day
    - **Dependencies**: PROJ-004
    - **Deliverable**: Complete development setup guide

---

## Phase 2: Core Architecture & Data Layer (Week 3-5)

### 2.1 Data Models & Types

- [ ] **ARCH-001**: Port TypeScript types to Rust
    - Convert `ipc/types.ts` to Rust structs with serde
    - Create shared type definitions between frontend/backend
    - Set up JSON serialization for Tauri commands
    - **Estimated**: 2 days
    - **Dependencies**: PROJ-005
    - **Deliverable**: Complete type system for item data, configs, etc.

- [ ] **ARCH-002**: Configuration system
    - Port `renderer/src/web/Config.ts` logic to Rust
    - Implement file-based config storage
    - Create config migration from EE2 format
    - Add validation and defaults
    - **Estimated**: 3 days
    - **Dependencies**: ARCH-001
    - **Deliverable**: Working configuration system with persistence

### 2.2 Core Services

- [ ] **ARCH-003**: Clipboard monitoring system
    - Port `main/src/shortcuts/HostClipboard.ts` to Rust
    - Implement cross-platform clipboard watching
    - Add PoE item text detection
    - Handle clipboard restore functionality
    - **Estimated**: 3 days
    - **Dependencies**: ARCH-001
    - **Deliverable**: Clipboard service that detects PoE items

- [ ] **ARCH-004**: HTTP client and API integration
    - Set up reqwest for HTTP requests
    - Implement rate limiting and caching
    - Port trade API integration (poe.ninja, official trade)
    - Add proxy support and error handling
    - **Estimated**: 4 days
    - **Dependencies**: ARCH-001
    - **Deliverable**: Working API client for all external services

- [ ] **ARCH-005**: Logging and error handling
    - Set up structured logging with tracing crate
    - Implement error propagation patterns
    - Create user-facing error messages
    - Add debug logging for troubleshooting
    - **Estimated**: 2 days
    - **Dependencies**: ARCH-002
    - **Deliverable**: Comprehensive logging and error handling

---

## Phase 3: Item Parsing Engine (Week 6-7)

### 3.1 Parser Core

- [ ] **PARSE-001**: Port item parsing logic
    - Convert `renderer/src/parser/Parser.ts` to Rust
    - Implement all item type detection (weapons, armor, gems, etc.)
    - Port affix parsing and mod recognition
    - Handle multi-language support
    - **Estimated**: 5 days
    - **Dependencies**: ARCH-001
    - **Deliverable**: Complete item parser matching EE2 functionality

- [ ] **PARSE-002**: Validation and testing
    - Create comprehensive test suite for parser
    - Port existing parser test cases from EE2
    - Add edge case handling and validation
    - Performance testing and optimization
    - **Estimated**: 3 days
    - **Dependencies**: PARSE-001
    - **Deliverable**: Fully tested parser with 100% accuracy

### 3.2 Data Integration

- [ ] **PARSE-003**: Game data integration
    - Port item database from `renderer/public/data/`
    - Implement data loading and indexing
    - Create efficient lookup structures
    - Add data validation and error handling
    - **Estimated**: 2 days
    - **Dependencies**: PARSE-001
    - **Deliverable**: Complete game data integration

---

## Phase 4: Native Windowing & Overlay System (Week 8-10)

### 4.1 Cross-Platform Window Management

- [ ] **WINDOW-001**: Basic window management
    - Implement window creation and positioning
    - Add transparency and click-through support
    - Create window state management
    - **Estimated**: 3 days
    - **Dependencies**: ARCH-005
    - **Deliverable**: Basic window system working on all platforms

- [ ] **WINDOW-002**: Linux overlay system (Wayland)
    - Implement gtk4-layer-shell integration
    - Create proper layer-shell surface management
    - Add input region handling for click-through
    - Implement Wayland compositor detection
    - **Estimated**: 5 days
    - **Dependencies**: WINDOW-001
    - **Deliverable**: Perfect overlay on Wayland (Hyprland, KDE, GNOME)

- [ ] **WINDOW-003**: Linux overlay system (X11)
    - Implement X11 window attachment logic
    - Port equivalent functionality to current electron-overlay-window
    - Add EWMH compliance for window managers
    - **Estimated**: 3 days
    - **Dependencies**: WINDOW-001
    - **Deliverable**: Overlay working on X11 systems

### 4.2 Platform-Specific Implementations

- [ ] **WINDOW-004**: Windows overlay system
    - Implement Windows API overlay attachment
    - Add DWM transparency and positioning
    - Handle fullscreen game detection
    - **Estimated**: 4 days
    - **Dependencies**: WINDOW-001
    - **Deliverable**: Native Windows overlay (better than current)

- [ ] **WINDOW-005**: macOS overlay system
    - Implement Cocoa window management
    - Add macOS-specific overlay positioning
    - Handle macOS security permissions
    - **Estimated**: 4 days
    - **Dependencies**: WINDOW-001
    - **Deliverable**: Native macOS overlay

### 4.3 Game Integration

- [ ] **WINDOW-006**: Game window detection
    - Implement cross-platform game window finding
    - Add process monitoring and window tracking
    - Handle game state changes (fullscreen, minimized, etc.)
    - **Estimated**: 3 days
    - **Dependencies**: WINDOW-002, WINDOW-003
    - **Deliverable**: Reliable game window attachment

---

## Phase 5: Input System & Global Shortcuts (Week 11-12)

### 5.1 Global Input Handling

- [ ] **INPUT-001**: Cross-platform global shortcuts
    - Implement global hotkey registration
    - Add xdg-desktop-portal integration for Wayland
    - Create fallback systems for different platforms
    - **Estimated**: 4 days
    - **Dependencies**: WINDOW-006
    - **Deliverable**: Working global shortcuts on all platforms

- [ ] **INPUT-002**: Advanced input features
    - Implement modifier key handling
    - Add configurable shortcut system
    - Create conflict detection and resolution
    - **Estimated**: 3 days
    - **Dependencies**: INPUT-001
    - **Deliverable**: Full shortcut customization system

### 5.2 Focus Management

- [ ] **INPUT-003**: Window focus control
    - Implement focus switching between game and overlay
    - Add platform-specific focus handling
    - Create focus state management
    - **Estimated**: 3 days
    - **Dependencies**: INPUT-001
    - **Deliverable**: Smooth focus transitions like Windows version

---

## Phase 6: Frontend Migration & UI (Week 13-16)

### 6.1 Core UI Components

- [ ] **UI-001**: Base component system
    - Port Tailwind configuration and design system
    - Create base components (buttons, inputs, modals, etc.)
    - Set up Vue 3 Composition API patterns
    - **Estimated**: 3 days
    - **Dependencies**: PROJ-003
    - **Deliverable**: Complete component library

- [ ] **UI-002**: Layout and navigation
    - Port main application layout
    - Implement navigation system
    - Create responsive design patterns
    - **Estimated**: 2 days
    - **Dependencies**: UI-001
    - **Deliverable**: Main app shell and navigation

### 6.2 Settings and Configuration UI

- [ ] **UI-003**: Settings interface
    - Port `renderer/src/web/settings/` components
    - Implement real-time configuration updates
    - Add validation and error handling
    - Create import/export functionality
    - **Estimated**: 4 days
    - **Dependencies**: UI-002, ARCH-002
    - **Deliverable**: Complete settings interface

- [ ] **UI-004**: Shortcut configuration
    - Create shortcut binding interface
    - Add conflict detection UI
    - Implement shortcut testing and validation
    - **Estimated**: 2 days
    - **Dependencies**: UI-003, INPUT-002
    - **Deliverable**: User-friendly shortcut configuration

### 6.3 Price Check Interface

- [ ] **UI-005**: Price check window
    - Port `renderer/src/web/price-check/PriceCheckWindow.vue`
    - Implement item display and parsing UI
    - Add price range controls and filters
    - **Estimated**: 5 days
    - **Dependencies**: UI-001, PARSE-002
    - **Deliverable**: Main price checking interface

- [ ] **UI-006**: Search and filter system
    - Port trade search interface
    - Implement advanced filtering options
    - Add search result display and sorting
    - **Estimated**: 4 days
    - **Dependencies**: UI-005, ARCH-004
    - **Deliverable**: Complete trade search interface

### 6.4 Additional Widgets

- [ ] **UI-007**: Item information widget
    - Port item wiki lookup functionality
    - Implement item database browsing
    - Add advanced item information display
    - **Estimated**: 3 days
    - **Dependencies**: UI-005
    - **Deliverable**: Item information system

---

## Phase 7: Integration & Feature Completion (Week 17-19)

### 7.1 Core Feature Integration

- [ ] **FEAT-001**: End-to-end price checking
    - Integrate clipboard monitoring with UI
    - Connect parser with price check interface
    - Add automatic item detection and display
    - **Estimated**: 3 days
    - **Dependencies**: UI-006, ARCH-003
    - **Deliverable**: Working price check from clipboard

- [ ] **FEAT-002**: Overlay positioning and behavior
    - Implement overlay show/hide logic
    - Add positioning relative to game window
    - Create auto-hide and focus management
    - **Estimated**: 4 days
    - **Dependencies**: FEAT-001, INPUT-003
    - **Deliverable**: Overlay behaves exactly like Windows version

- [ ] **FEAT-003**: Advanced features
    - Implement stash search functionality
    - Add chat integration features
    - Port any remaining EE2-specific features
    - **Estimated**: 4 days
    - **Dependencies**: FEAT-002
    - **Deliverable**: Feature parity with EE2

### 7.2 System Integration

- [ ] **FEAT-004**: System tray and notifications
    - Implement system tray functionality
    - Add desktop notifications
    - Create context menus and quick actions
    - **Estimated**: 2 days
    - **Dependencies**: FEAT-001
    - **Deliverable**: Full system integration

- [ ] **FEAT-005**: Auto-updater system
    - Implement automatic update checking
    - Add update download and installation
    - Create update notification system
    - **Estimated**: 3 days
    - **Dependencies**: PROJ-004
    - **Deliverable**: Automatic update system

---

## Phase 8: Platform-Specific Polish (Week 20-21)

### 8.1 Linux Integration

- [ ] **LINUX-001**: Desktop integration
    - Create proper .desktop file generation
    - Add MIME type associations
    - Implement freedesktop.org standards compliance
    - **Estimated**: 2 days
    - **Dependencies**: FEAT-004
    - **Deliverable**: Native Linux desktop experience

- [ ] **LINUX-002**: Package management
    - Create AppImage packaging
    - Set up Flatpak distribution
    - Create deb/rpm packages
    - **Estimated**: 3 days
    - **Dependencies**: LINUX-001
    - **Deliverable**: Multiple Linux distribution options

- [ ] **LINUX-003**: Tiling window manager support
    - Create window rule generation for popular WMs
    - Add Hyprland-specific integration
    - Test with i3, sway, bspwm, etc.
    - **Estimated**: 2 days
    - **Dependencies**: LINUX-001
    - **Deliverable**: Perfect tiling WM integration

### 8.2 Windows & macOS Polish

- [ ] **WIN-001**: Windows-specific features
    - Add Windows installer with proper associations
    - Implement Windows security exclusions setup
    - Create Windows-specific documentation
    - **Estimated**: 2 days
    - **Dependencies**: FEAT-005
    - **Deliverable**: Professional Windows experience

- [ ] **MAC-001**: macOS-specific features
    - Create macOS app bundle
    - Handle macOS security permissions properly
    - Add macOS-specific keyboard shortcuts
    - **Estimated**: 2 days
    - **Dependencies**: FEAT-005
    - **Deliverable**: Native macOS experience

---

## Phase 9: Testing & Quality Assurance (Week 22-24)

### 9.1 Automated Testing

- [ ] **TEST-001**: Unit test coverage
    - Create comprehensive unit tests for all Rust modules
    - Add integration tests for Tauri commands
    - Set up test coverage reporting
    - **Estimated**: 5 days
    - **Dependencies**: All core features complete
    - **Deliverable**: >90% test coverage

- [ ] **TEST-002**: End-to-end testing
    - Create automated UI testing with Playwright/similar
    - Add cross-platform testing scenarios
    - Test overlay behavior on different systems
    - **Estimated**: 4 days
    - **Dependencies**: TEST-001
    - **Deliverable**: Automated E2E test suite

### 9.2 Manual Testing & Polish

- [ ] **TEST-003**: Cross-platform validation
    - Test on Windows 10/11
    - Test on macOS (Intel and Apple Silicon)
    - Test on major Linux distributions
    - **Estimated**: 4 days
    - **Dependencies**: TEST-002
    - **Deliverable**: Verified compatibility matrix

- [ ] **TEST-004**: Performance optimization
    - Profile memory usage and optimization
    - Optimize startup time and responsiveness
    - Test with large item databases
    - **Estimated**: 3 days
    - **Dependencies**: TEST-003
    - **Deliverable**: Performance benchmarks and optimizations

### 9.3 User Experience Polish

- [ ] **TEST-005**: Accessibility and usability
    - Add keyboard navigation support
    - Implement proper focus management
    - Create user onboarding experience
    - **Estimated**: 3 days
    - **Dependencies**: TEST-003
    - **Deliverable**: Accessible, user-friendly interface

---

## Phase 10: Documentation & Release (Week 25-26)

### 10.1 Documentation

- [ ] **DOC-001**: User documentation
    - Create comprehensive user guide
    - Document all features and configuration options
    - Create troubleshooting guide
    - **Estimated**: 3 days
    - **Dependencies**: TEST-005
    - **Deliverable**: Complete user documentation

- [ ] **DOC-002**: Developer documentation
    - Document build and development setup
    - Create contribution guidelines
    - Document architecture and design decisions
    - **Estimated**: 2 days
    - **Dependencies**: DOC-001
    - **Deliverable**: Complete developer documentation

### 10.2 Release Preparation

- [ ] **REL-001**: Release pipeline
    - Set up automated release builds
    - Create release notes and changelog
    - Set up distribution channels
    - **Estimated**: 2 days
    - **Dependencies**: DOC-002
    - **Deliverable**: Automated release pipeline

- [ ] **REL-002**: Beta testing program
    - Recruit beta testers from community
    - Set up feedback collection system
    - Create beta testing documentation
    - **Estimated**: 3 days
    - **Dependencies**: REL-001
    - **Deliverable**: Active beta testing program

---

## Phase 11: Community & Growth (Week 27+)

### 11.1 Community Building

- [ ] **COMM-001**: Community channels
    - Set up Discord/Reddit community
    - Create GitHub issue templates
    - Establish community guidelines
    - **Estimated**: 2 days
    - **Dependencies**: REL-002
    - **Deliverable**: Active community channels

- [ ] **COMM-002**: Extension architecture
    - Design plugin system for additional tools
    - Create extension API documentation
    - Build example extensions
    - **Estimated**: 5 days
    - **Dependencies**: COMM-001
    - **Deliverable**: Extensible architecture for exile-tools suite

---

## Risk Mitigation & Dependencies

### High-Risk Items

1. **WINDOW-002** (Wayland overlay) - Most complex technical challenge
2. **PARSE-001** (Parser port) - Critical for core functionality
3. **UI-005** (Price check UI) - Most complex UI component
4. **FEAT-002** (Overlay behavior) - Must match existing UX exactly

### Critical Path Dependencies

```
PROJ-001 → PROJ-002 → ARCH-001 → PARSE-001 → WINDOW-001 → WINDOW-002 → UI-005 → FEAT-001
```

### Parallel Development Opportunities

- UI components can be developed while backend services are being built
- Platform-specific overlay implementations can be done in parallel
- Testing can begin early with automated test setup

---

## Resource Requirements

### Technical Skills Needed

- **Rust**: Advanced (Tauri, async, system APIs)
- **Frontend**: Intermediate (Vue 3, TypeScript, Tailwind)
- **Linux**: Advanced (Wayland protocols, X11, packaging)
- **Cross-platform**: Intermediate (Windows/macOS APIs)

### Development Tools

- Rust toolchain + Tauri CLI
- Node.js + modern frontend tooling
- Cross-platform testing environments
- Linux development VM/hardware for testing

### External Dependencies

- Tauri framework stability
- gtk4-layer-shell library
- Various system APIs and permissions

---

## Success Metrics

### Functional Goals

- [ ] 100% feature parity with EE2
- [ ] Perfect overlay on all platforms (especially Wayland)
- [ ] <3 second startup time
- [ ] <100MB memory usage
- [ ] Cross-platform build and distribution

### Quality Goals

- [ ] > 90% automated test coverage
- [ ] Zero crashes in normal usage
- [ ] Professional UI/UX matching modern desktop apps
- [ ] Comprehensive documentation
- [ ] Active community adoption

---

## Estimated Timeline Summary

**Total Duration:** 26 weeks (6 months)

- **Phase 1-3:** Foundation (5 weeks)
- **Phase 4-5:** Native systems (5 weeks)
- **Phase 6:** UI migration (4 weeks)
- **Phase 7:** Integration (3 weeks)
- **Phase 8:** Platform polish (2 weeks)
- **Phase 9:** Testing (3 weeks)
- **Phase 10:** Release (2 weeks)
- **Phase 11:** Community (2+ weeks)

**Major Milestones:**

- Week 5: Core architecture complete
- Week 10: Native overlay working on Linux
- Week 16: UI migration complete
- Week 21: All platforms working
- Week 26: Public release ready

This timeline assumes dedicated full-time development. Adjust accordingly for part-time development or team size.
