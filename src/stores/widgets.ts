import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";

import type { Widget, WidgetManager, WidgetMenu } from "@/types/widgets";

export const useWidgetStore = defineStore("widgets", () => {
    // Core state - Initialize with default menu widget
    const widgets = ref<Widget[]>([
        {
            wmId: 1,
            wmType: "widget-menu",
            wmTitle: "Main Menu",
            wmWants: "show",
            wmZorder: 1,
            wmFlags: [],
            anchor: { pos: "tl", x: 50, y: 50 },
            alwaysShow: true,
        } as WidgetMenu,
    ]);
    const active = shallowRef<boolean>(false);
    const gameFocused = shallowRef<boolean>(false);
    const hideUI = shallowRef<boolean>(false);
    const showEditingNotification = shallowRef<boolean>(false);

    // Window size management
    const size = shallowRef({
        width: typeof window !== "undefined" ? window.innerWidth : 1200,
        height: typeof window !== "undefined" ? window.innerHeight : 800,
    });

    // Initialize window resize listener
    if (typeof window !== "undefined") {
        window.addEventListener("resize", () => {
            size.value = {
                width: window.innerWidth,
                height: window.innerHeight,
            };
        });
    }

    // Computed values
    const poePanelWidth = computed(() => {
        // sidebar is 986px at Wx1600H (from original EE2)
        const ratio = 986 / 1600;
        return size.value.height * ratio;
    });

    const topmostWidget = computed<Widget>(() => {
        // guaranteed to always exist because of the 'widget-menu'
        const validWidgets = widgets.value
            .filter(w => w.wmZorder !== "exclusive" && w.wmZorder !== null)
            .sort((a, b) => (b.wmZorder as number) - (a.wmZorder as number));

        return validWidgets[0] ?? widgets.value[0];
    });

    const topmostOrExclusiveWidget = computed<Widget>(() => {
        const showExclusive = widgets.value.find(
            w => w.wmZorder === "exclusive" && w.wmWants === "show"
        );

        return showExclusive ?? topmostWidget.value;
    });

    const visibilityState = computed(() => {
        let showExclusive = widgets.value.find(
            w => w.wmZorder === "exclusive" && w.wmWants === "show"
        );

        if (!active.value && showExclusive?.wmFlags.includes("invisible-on-blur")) {
            showExclusive = undefined;
        }

        return widgets.value.map(w => ({
            wmId: w.wmId,
            isVisible: hideUI.value
                ? active.value && w.wmWants === "show" && w.wmFlags.includes("ignore-ui-visibility")
                : !active.value && w.wmFlags.includes("invisible-on-blur")
                  ? false
                  : showExclusive
                    ? w === showExclusive
                    : w.wmWants === "show",
        }));
    });

    // Widget management functions
    const show = (wmId: number): void => {
        bringToTop(wmId);
        const topmostWidget = topmostOrExclusiveWidget.value;
        if (topmostWidget.wmZorder === "exclusive") {
            hide(topmostWidget.wmId);
        }
        const widget = widgets.value.find(_ => _.wmId === wmId);
        if (widget) {
            widget.wmWants = "show";
        }
    };

    const hide = (wmId: number): void => {
        const widget = widgets.value.find(_ => _.wmId === wmId);
        if (widget) {
            widget.wmWants = "hide";
        }
    };

    const remove = (wmId: number): void => {
        widgets.value = widgets.value.filter(_ => _.wmId !== wmId);
    };

    const setFlag = (wmId: number, flag: string, state: boolean): boolean => {
        const widget = widgets.value.find(_ => _.wmId === wmId);
        if (!widget) {
            return false;
        }

        const hasFlag = widget.wmFlags.includes(flag);
        if (state === false && hasFlag === true) {
            widget.wmFlags = widget.wmFlags.filter(_ => _ !== flag);
            return true;
        }
        if (state === true && hasFlag === false) {
            widget.wmFlags.push(flag);
            return true;
        }
        return false;
    };

    const bringToTop = (wmId: number): void => {
        if (wmId === topmostWidget.value.wmId) {
            return;
        }

        const widget = widgets.value.find(_ => _.wmId === wmId);
        if (widget && widget.wmZorder !== "exclusive") {
            widget.wmZorder = (topmostWidget.value.wmZorder as number) + 1;
        }
    };

    const create = (wmType: string): void => {
        widgets.value.push({
            wmId: Math.max(0, ...widgets.value.map(_ => _.wmId)) + 1,
            wmType,
            wmTitle: "",
            wmWants: "hide",
            wmZorder: null,
            wmFlags: ["uninitialized"],
        });
    };

    const isVisible = (wmId: number): boolean => {
        const state = visibilityState.value.find(_ => _.wmId === wmId);
        return state ? state.isVisible : false;
    };

    // Focus management
    const setActive = (newActive: boolean): void => {
        active.value = newActive;
        if (newActive === false) {
            for (const w of widgets.value) {
                if (w.wmFlags.includes("hide-on-blur")) {
                    hide(w.wmId);
                }
            }
        } else {
            for (const w of widgets.value) {
                if (w.wmFlags.includes("hide-on-focus")) {
                    hide(w.wmId);
                }
            }
        }
    };

    const setGameFocused = (focused: boolean): void => {
        gameFocused.value = focused;
        if (focused && active.value) {
            active.value = false;
        }
    };

    const setHideUI = (hidden: boolean): void => {
        hideUI.value = hidden;
    };

    const setShowEditingNotification = (show: boolean): void => {
        showEditingNotification.value = show;
    };

    // Widget manager interface for dependency injection
    const widgetManager: WidgetManager = {
        poePanelWidth,
        size,
        active,
        widgets: computed(() => widgets.value),
        show,
        hide,
        remove,
        bringToTop,
        create,
        setFlag,
        isVisible,
    };

    return {
        // State
        widgets,
        active,
        gameFocused,
        hideUI,
        showEditingNotification,
        size,

        // Computed
        poePanelWidth,
        topmostWidget,
        topmostOrExclusiveWidget,
        visibilityState,

        // Actions
        show,
        hide,
        remove,
        setFlag,
        bringToTop,
        create,
        isVisible,
        setActive,
        setGameFocused,
        setHideUI,
        setShowEditingNotification,

        // Widget manager interface
        widgetManager,
    };
});
