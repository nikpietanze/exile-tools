import type { ComputedRef, Ref } from "vue";

export interface Widget {
    wmId: number;
    wmType: string;
    wmTitle: string;
    wmWants: "show" | "hide";
    wmZorder: number | "exclusive" | null;
    wmFlags: Array<WellKnownFlag | string>;
}

export interface WidgetSpec {
    type: string;
    instances: "single" | "multi";
    trNameKey?: string;
    initInstance?: () => Widget;
    defaultInstances?: () => Widget[];
}

export type WellKnownFlag =
    | "uninitialized"
    | "menu::skip"
    | "has-browser"
    | "invisible-on-blur"
    | "hide-on-blur"
    | "hide-on-focus"
    | "ignore-ui-visibility";

export interface Anchor {
    pos: string;
    x: number;
    y: number;
}

export interface WidgetManager {
    poePanelWidth: ComputedRef<number>;
    size: Ref<{ width: number; height: number }>;
    active: Ref<boolean>;
    widgets: ComputedRef<Widget[]>;
    show: (wmId: number) => void;
    hide: (wmId: number) => void;
    remove: (wmId: number) => void;
    bringToTop: (wmId: number) => void;
    create: (wmType: string) => void;
    setFlag: (wmId: number, flag: string, state: boolean) => void;
    isVisible: (wmId: number) => boolean;
}

// Specific widget interfaces
export interface WidgetMenu extends Widget {
    anchor: Anchor;
    alwaysShow: boolean;
}

export interface PriceCheckWidget extends Widget {
    hotkey: string | null;
    hotkeyHold: string;
    hotkeyLocked: string | null;
    showSeller: false | "account" | "ign";
    searchStatRange: number;
    showRateLimitState: boolean;
    apiLatencySeconds: number;
    collapseListings: "api" | "app";
    smartInitialSearch: boolean;
    lockedInitialSearch: boolean;
    activateStockFilter: boolean;
    showCursor: boolean;
    requestPricePrediction: boolean;
    builtinBrowser: boolean;
    rememberCurrency: boolean;
    defaultAllSelected: boolean;
    itemHoverTooltip: "off" | "keybind" | "always";
    autoFillEmptyRuneSockets: "Iron Rune" | false;
    alwaysShowTier: boolean;
    openItemEditorAbove: boolean;
}

export interface StopwatchWidget extends Widget {
    anchor: Anchor;
    toggleKey: string | null;
    resetKey: string | null;
}

export interface DelveGridWidget extends Widget {
    toggleKey: string | null;
}

export interface ImageStripWidget extends Widget {
    anchor: Anchor;
    images: Array<{
        id: number;
        url: string;
    }>;
}

export interface StashSearchWidget extends Widget {
    anchor: Anchor;
    displayMode: "strings" | "images";
    entries: Array<{
        id: number;
        text: string;
        hotkey: string | null;
    }>;
}

export interface ItemCheckWidget extends Widget {
    maps: string[];
    hideUnlessHovered: boolean;
    chaosPriceThreshold: number;
    showRateLimitState: boolean;
    requestPricePrediction: boolean;
}

export interface ItemSearchWidget extends Widget {
    entries: Array<{
        id: number;
        text: string;
        hotkey: string | null;
    }>;
}
