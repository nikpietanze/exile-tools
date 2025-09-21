# Frontend Migration Plan: EE2 → Native Exile Tools

## Component Inventory & Migration Priority

### Core Architecture (CRITICAL - Week 1-2)

#### 1. **Widget System** - The Foundation
**Files to Port:**
- `overlay/widget-registry.ts` - Widget registration and management
- `overlay/interfaces.ts` - Widget type definitions
- `overlay/OverlayWindow.vue` - Main overlay container
- `overlay/Widget.vue` - Base widget component
- `Config.ts` - Configuration management system

**Why Critical:** Everything else depends on this widget architecture.

#### 2. **IPC Layer** - Backend Communication  
**Files to Port:**
- `background/IPC.ts` - Communication with backend
- Convert Electron IPC to Tauri commands

**Why Critical:** All backend communication flows through this.

### Primary Features (HIGH PRIORITY - Week 3-4)

#### 3. **Price Checking** - Main Feature
**Files to Port:**
- `price-check/PriceCheckWindow.vue` - Main price check interface (483 lines!)
- `price-check/CheckedItem.vue` - Item display component
- `price-check/filters/` - All 26 filter components
- `price-check/trade/` - Trade API integration (16 files)
- `price-check/BackgroundInfo.vue` - Additional item info

**Why High Priority:** This is the core functionality users expect.

#### 4. **Settings System** - Essential for Configuration
**Files to Port:**
- `settings/SettingsWindow.vue` - Main settings interface
- `settings/general.vue` - General settings
- `settings/hotkeys.vue` - Hotkey configuration
- `settings/HotkeyInput.vue` - Hotkey input component
- All other settings modules (8 files total)

**Why High Priority:** Users need to configure the app.

### Secondary Features (MEDIUM PRIORITY - Week 5-6)

#### 5. **Item Tools**
**Files to Port:**
- `item-check/WidgetItemCheck.vue` - Item information widget
- `item-search/WidgetItemSearch.vue` - Item database search
- `map-check/` - Map checking tools (7 files)

#### 6. **Utility Widgets**
**Files to Port:**
- `stash-search/WidgetStashSearch.vue` - Stash search functionality
- `stopwatch/WidgetTimer.vue` - Timer widget
- `overlay/WidgetMenu.vue` - Main menu widget

### Supporting Components (LOW PRIORITY - Week 7-8)

#### 7. **UI Components**
**Files to Port:**
- `ui/` - All 12 UI components (UiCheckbox, UiToggle, etc.)
- Can be replaced with shadcn equivalents where possible

#### 8. **Advanced Features**
**Files to Port:**
- `overlay/WidgetDelveGrid.vue` - Delve grid overlay
- `overlay/WidgetImageStrip.vue` - Image strip widget
- Help system, debug tools, etc.

## Migration Strategy: Incremental Port

### Phase 1: Core Infrastructure (PROJ-003 continuation)
```typescript
// 1. Port widget system foundation
src/
├── stores/
│   ├── config.ts           // Port Config.ts
│   ├── widgets.ts          // Widget management store
│   └── ipc.ts              // Tauri IPC layer
├── components/
│   ├── overlay/
│   │   ├── OverlayWindow.vue    // Main container
│   │   ├── Widget.vue           // Base widget
│   │   └── WidgetManager.ts     // Widget registration
│   └── ui/                      // shadcn components
└── types/
    └── widgets.ts          // Widget interfaces
```

### Phase 2: Price Checking (Primary Feature)
```typescript
src/
├── components/
│   ├── price-check/
│   │   ├── PriceCheckWindow.vue  // Main interface
│   │   ├── CheckedItem.vue       // Item display
│   │   ├── filters/              // All filter components
│   │   └── trade/                // Trade API integration
│   └── items/
│       └── ItemEditor.vue        // Item editing interface
└── stores/
    ├── prices.ts           // Price data management
    ├── trades.ts           // Trade search state
    └── items.ts            // Item parsing and state
```

### Phase 3: Settings & Configuration
```typescript
src/
├── components/
│   └── settings/
│       ├── SettingsWindow.vue    // Main settings
│       ├── GeneralSettings.vue   // General config
│       ├── HotkeySettings.vue    // Hotkey config
│       └── HotkeyInput.vue       // Hotkey input
└── stores/
    └── settings.ts         // Settings management
```

## Key Technical Challenges

### 1. **IPC Layer Conversion** (HIGHEST PRIORITY)
**Current (Electron):**
```typescript
Host.sendEvent({ name: "CLIENT->MAIN::save-config", payload: config });
Host.onEvent("MAIN->CLIENT::config-changed", callback);
```

**Target (Tauri):**
```typescript
await invoke("save_config", { config });
await listen("config_changed", callback);
```

### 2. **Widget Management System**
**Current:** Complex widget z-order, show/hide, lifecycle management
**Challenge:** Need to maintain exact same behavior
**Solution:** Port the widget manager as a Pinia store

### 3. **Configuration System**
**Current:** File-based JSON config with complex validation
**Challenge:** Need to maintain compatibility with existing configs
**Solution:** Create migration layer for existing EE2 configs

### 4. **Trade API Integration**
**Current:** 16 files of trade API logic
**Challenge:** Complex rate limiting, caching, request building
**Solution:** Port directly to Rust backend for better performance

## Revised TODO for PROJ-003

Actually, PROJ-003 should be:

**PROJ-003: Frontend Architecture Foundation**
- [ ] Port widget system core (interfaces, registry, management)
- [ ] Set up Pinia stores for state management
- [ ] Create IPC layer (Tauri commands wrapper)
- [ ] Port basic UI components to shadcn equivalents
- [ ] Set up routing/navigation between widgets

**Estimated:** 1 week (not 1 day as originally thought)
**Dependencies:** PROJ-002 ✅
**Deliverable:** Working widget foundation ready for feature porting

## Critical Insight: This is NOT a simple rewrite

The original EE2 has:
- **28,886 lines of code** across 224 TypeScript files
- **Complex widget architecture** with dynamic loading
- **Sophisticated price checking** with 26+ filter components  
- **Advanced trade integration** with rate limiting and caching
- **Comprehensive settings system** with hotkey management

This is a **substantial application** that will require careful, systematic porting to maintain feature parity.

## Recommended Next Steps

1. **Complete PROJ-003** as widget architecture foundation (1 week)
2. **Port price checking core** (2 weeks) 
3. **Add settings system** (1 week)
4. **Port remaining widgets incrementally** (2-3 weeks)

**Total realistic timeline: 6-7 weeks for feature parity**

Should we proceed with properly porting the widget architecture foundation for PROJ-003?