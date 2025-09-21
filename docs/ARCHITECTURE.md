# Architecture Overview

## High-Level Architecture

Exile Tools follows a modern native application architecture using Tauri, which combines the best of web technologies
with native system access.

```
┌─────────────────────────────────────────────────────────────┐
│                        User Interface                      │
│                     (Vue 3 + Tailwind)                     │
└─────────────────┬───────────────────────────────────────────┘
                  │ Tauri IPC (JSON-RPC)
┌─────────────────┴───────────────────────────────────────────┐
│                    Rust Backend                             │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────────────────┐ │
│  │   Config    │ │  Clipboard  │ │      Overlay System     │ │
│  │ Management  │ │ Monitoring  │ │                         │ │
│  └─────────────┘ └─────────────┘ │ ┌─────────┐ ┌─────────┐ │ │
│                                  │ │Windows  │ │ Linux   │ │ │
│  ┌─────────────┐ ┌─────────────┐ │ │Overlay  │ │Overlay  │ │ │
│  │    HTTP     │ │   Global    │ │ └─────────┘ └─────────┘ │ │
│  │   Client    │ │ Shortcuts   │ │ ┌─────────┐             │ │
│  └─────────────┘ └─────────────┘ │ │ macOS   │             │ │
│                                  │ │Overlay  │             │ │
│  ┌─────────────┐ ┌─────────────┐ │ └─────────┘             │ │
│  │Item Parser  │ │   Logging   │ └─────────────────────────┘ │
│  └─────────────┘ └─────────────┘                             │
└─────────────────┬───────────────────────────────────────────┘
                  │ Native System APIs
┌─────────────────┴───────────────────────────────────────────┐
│                     Operating System                       │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────────────────┐ │
│  │   Window    │ │   Input     │ │      File System        │ │
│  │ Management  │ │   System    │ │                         │ │
│  └─────────────┘ └─────────────┘ └─────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Core Components

### 1. Frontend Layer (Vue 3 + TypeScript)

**Responsibilities:**

- User interface and interaction
- State management (Pinia)
- Real-time data display
- Settings configuration

**Key Technologies:**

- Vue 3 with Composition API
- TypeScript for type safety
- Tailwind CSS for styling
- Vite for development and bundling

### 2. Backend Layer (Rust + Tauri)

**Responsibilities:**

- Native system integration
- Cross-platform overlay management
- Item parsing and data processing
- HTTP client for external APIs
- Configuration persistence

**Key Technologies:**

- Rust for performance and safety
- Tauri for web-native bridge
- Platform-specific APIs (Win32, X11, Wayland, Cocoa)

### 3. IPC Communication

**Tauri Commands**: Type-safe communication between frontend and backend

- Frontend calls backend functions via `invoke()`
- Backend exposes commands with `#[tauri::command]`
- JSON serialization for complex data types
- Error handling and validation

## Platform-Specific Architecture

### Linux (Primary Focus)

#### Wayland Implementation

```
┌─────────────────────────────────────┐
│           Exile Tools UI            │
└─────────────────┬───────────────────┘
                  │ Tauri IPC
┌─────────────────┴───────────────────┐
│         Rust Backend                │
│                                     │
│  ┌─────────────────────────────────┐│
│  │     GTK4 Layer Shell            ││
│  │                                 ││
│  │  ┌─────────────────────────────┐││
│  │  │    Wayland Protocols        │││
│  │  │                             │││
│  │  │ • layer-shell-unstable-v1   │││
│  │  │ • xdg-shell                 │││
│  │  │ • wlr-layer-shell-unstable  │││
│  │  └─────────────────────────────┘││
│  └─────────────────────────────────┘│
└─────────────────────────────────────┘
```

**Key Features:**

- Layer-shell surfaces for proper overlay stacking
- Input regions for click-through behavior
- Multi-monitor support
- Compositor-agnostic implementation

#### X11 Implementation

```
┌─────────────────────────────────────┐
│           Exile Tools UI            │
└─────────────────┬───────────────────┘
                  │ Tauri IPC
┌─────────────────┴───────────────────┐
│         Rust Backend                │
│                                     │
│  ┌─────────────────────────────────┐│
│  │         X11 APIs                ││
│  │                                 ││
│  │ • XGetWindowProperty            ││
│  │ • XSetWindowAttributes          ││
│  │ • XComposite extension          ││
│  │ • EWMH (_NET_WM_* properties)   ││
│  └─────────────────────────────────┘│
└─────────────────────────────────────┘
```

### Windows Implementation

```
┌─────────────────────────────────────┐
│           Exile Tools UI            │
└─────────────────┬───────────────────┘
                  │ Tauri IPC
┌─────────────────┴───────────────────┐
│         Rust Backend                │
│                                     │
│  ┌─────────────────────────────────┐│
│  │        Win32 APIs               ││
│  │                                 ││
│  │ • SetWindowPos                  ││
│  │ • SetLayeredWindowAttributes    ││
│  │ • SetWindowsHookEx              ││
│  │ • DwmExtendFrameIntoClientArea  ││
│  └─────────────────────────────────┘│
└─────────────────────────────────────┘
```

### macOS Implementation

```
┌─────────────────────────────────────┐
│           Exile Tools UI            │
└─────────────────┬───────────────────┘
                  │ Tauri IPC
┌─────────────────┴───────────────────┐
│         Rust Backend                │
│                                     │
│  ┌─────────────────────────────────┐│
│  │       Cocoa APIs                ││
│  │                                 ││
│  │ • NSWindow management           ││
│  │ • CGWindow services             ││
│  │ • Accessibility permissions     ││
│  │ • NSEvent global monitoring     ││
│  └─────────────────────────────────┘│
└─────────────────────────────────────┘
```

## Data Flow Architecture

### Item Price Checking Flow

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│   Game      │    │  Clipboard  │    │    Item     │    │  Trade API  │
│             │    │  Monitor    │    │   Parser    │    │   Client    │
│ Ctrl+C      ├───►│             ├───►│             ├───►│             │
│ (Copy Item) │    │ Raw Text    │    │ Parsed Item │    │ Search      │
└─────────────┘    └─────────────┘    └─────────────┘    │ Results     │
                                                         └─────┬───────┘
┌─────────────┐    ┌─────────────┐    ┌─────────────┐          │
│    User     │    │  Price      │    │ Results     │          │
│ Interface   │◄───┤ Analysis    │◄───┤ Processing  │◄─────────┘
│ (Overlay)   │    │             │    │             │
└─────────────┘    └─────────────┘    └─────────────┘
```

### Configuration Management

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   UI Settings   │    │  Configuration  │    │   File System   │
│   Component     │    │    Manager      │    │                │
│                 ├───►│                 ├───►│  config.json   │
│ User Changes    │    │ Validation      │    │                │
└─────────────────┘    │ Persistence     │    └─────────────────┘
                       └─────────────────┘
```

## Error Handling Strategy

### Rust Backend

```rust
// Custom error types with context
#[derive(Debug, thiserror::Error)]
pub enum ExileError {
    #[error("Failed to parse item: {0}")]
    ParseError(String),

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("System error: {0}")]
    SystemError(String),
}

// Results propagate to frontend
#[tauri::command]
async fn parse_item(text: String) -> Result<ParsedItem, ExileError> {
    // Implementation with proper error handling
}
```

### Frontend Error Handling

```typescript
// Centralized error handling
export class ErrorHandler {
    static async handleTauriError(error: unknown) {
        // Log error, show user notification, etc.
    }
}
```

## Performance Considerations

### Memory Management

- **Rust**: Zero-cost abstractions, no garbage collection
- **Frontend**: Vue 3 reactivity system optimizations
- **IPC**: Efficient JSON serialization with serde

### Startup Performance

1. **Lazy Loading**: Load heavy components on-demand
2. **Parallel Initialization**: Initialize backend services concurrently
3. **Caching**: Cache parsed game data and configuration

### Runtime Performance

- **Background Processing**: Non-blocking clipboard monitoring
- **Efficient Parsing**: Optimized item text parsing algorithms
- **API Rate Limiting**: Respect external API limits

## Security Model

### Tauri Security

- **CSP**: Content Security Policy for web content
- **API Allowlisting**: Only expose needed Tauri APIs
- **Filesystem Access**: Limited to application data directory

### Platform Security

- **Linux**: No elevated permissions required
- **Windows**: Standard user permissions (no UAC prompts)
- **macOS**: Accessibility permissions for global shortcuts only

## Development Patterns

### Command Pattern (Tauri IPC)

```rust
// Backend command
#[tauri::command]
async fn get_item_price(item: ParsedItem) -> Result<PriceInfo, String> {
    // Implementation
}
```

```typescript
// Frontend usage
const priceInfo = await invoke("get_item_price", { item: parsedItem });
```

### Observer Pattern (State Management)

```typescript
// Reactive state with Pinia
export const useItemStore = defineStore("items", () => {
    const currentItem = ref<ParsedItem | null>(null);

    // Computed values automatically update
    const hasValidItem = computed(() => currentItem.value !== null);

    return { currentItem, hasValidItem };
});
```

### Strategy Pattern (Platform Overlays)

```rust
trait OverlayProvider {
    fn create_overlay(&self) -> Result<OverlayWindow, OverlayError>;
    fn position_overlay(&self, window: &OverlayWindow) -> Result<(), OverlayError>;
    fn set_click_through(&self, enabled: bool) -> Result<(), OverlayError>;
}

struct WaylandOverlay;
struct X11Overlay;
struct WindowsOverlay;

// Each implements OverlayProvider with platform-specific logic
```

## Testing Architecture

### Unit Tests

- **Rust**: Built-in `cargo test` framework
- **Frontend**: Vitest for Vue components

### Integration Tests

- **Tauri Commands**: Test frontend-backend communication
- **Platform Features**: Test overlay behavior on each platform

### End-to-End Tests

- **User Workflows**: Complete price checking flows
- **Cross-Platform**: Automated testing on CI/CD

This architecture provides a solid foundation for a performant, maintainable, and truly cross-platform application while
maintaining the specific focus on Linux compatibility that was the original motivation for this rewrite.
