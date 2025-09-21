<script setup lang="ts">
import { computed, provide, watch, nextTick, onMounted } from "vue";

import { useWidgetStore } from "@/stores/widgets";
import { useConfigStore } from "@/stores/config";
import { registry } from "@/components/widgets/WidgetRegistry";
import Widget from "@/components/widgets/Widget.vue";

// Store setup
const widgetStore = useWidgetStore();
const configStore = useConfigStore();

// Provide widget manager for child components
provide("wm", widgetStore.widgetManager);

// Computed properties
const overlayBackground = computed<string | undefined>(() => {
    if (!widgetStore.active) {
        return undefined;
    }
    return configStore.config.overlayBackground;
});

const overlayKey = computed(() => configStore.config.overlayKey);

// Watch for widget changes
watch(
    () => widgetStore.topmostOrExclusiveWidget,
    (widget, wasWidget) => {
        widgetStore.setShowEditingNotification(widget.wmType === "settings");

        // TODO: Save config when leaving settings (port from original)
        if (wasWidget && wasWidget.wmZorder === "exclusive" && wasWidget.wmType !== "settings") {
            configStore.saveConfig();
        }
    },
    { immediate: false }
);

watch(
    () => widgetStore.active,
    active => {
        if (active) {
            widgetStore.setShowEditingNotification(false);
        }
    }
);

// Event handlers
const handleBackgroundClick = (): void => {
    const config = configStore.config;

    if (config.overlayAlwaysClose) {
        // TODO: Send focus-game event to backend
        console.warn("TODO: Send focus-game event");
    } else if (config.overlayBackgroundClose) {
        // TODO: Send focus-game event to backend
        console.warn("TODO: Send focus-game event");
    } else {
        // Handle non-electron mode
        const widget = widgetStore.topmostOrExclusiveWidget;
        if (widget.wmZorder === "exclusive") {
            widgetStore.hide(widget.wmId);
        }
    }
};

// Window lifecycle
onMounted(() => {
    nextTick(() => {
        // TODO: Send used-recently event
        // TODO: Push host config
        console.warn("TODO: Initialize widget system with backend");
    });
});

// Handle window blur/focus for config saving
if (typeof window !== "undefined") {
    window.addEventListener("blur", () => {
        nextTick(() => {
            configStore.saveConfig();
        });
    });

    window.addEventListener("focus", () => {
        // TODO: Send used-recently event to backend
        console.warn("TODO: Send focus event to backend");
    });
}

// Helper function for log slicing (from original)
function sliceLastLines(text: string, numLines: number): string {
    let lfIndex = text.length - 1;
    for (let i = 0; i < numLines; i++) {
        lfIndex = text.lastIndexOf("\n", lfIndex - 1);
        if (lfIndex === -1) {
            return text;
        }
    }
    return text.slice(lfIndex + 1);
}

// Placeholder for logs (TODO: implement logging system)
const logs = computed(() => sliceLastLines("Debug logs will appear here...", 11));
</script>

<template>
    <div
        id="overlay-window"
        class="overflow-hidden relative w-full h-full"
        :style="{ '--game-panel': widgetStore.poePanelWidth.toFixed(4) + 'px' }"
    >
        <!-- Background overlay -->
        <div
            style="top: 0; left: 0; height: 100%; width: 100%; position: absolute"
            :style="{ background: overlayBackground }"
            @click="handleBackgroundClick"
        />

        <!-- Dynamic widgets -->
        <template v-for="widget of widgetStore.widgets" :key="widget.wmId">
            <Widget v-show="widgetStore.isVisible(widget.wmId)" :config="widget">
                <component :is="registry.getWidgetComponent(widget.wmType)" :config="widget" />
            </Widget>
        </template>

        <!-- Debug logs -->
        <pre
            v-if="!widgetStore.active && configStore.config.logKeys"
            class="widget-default-style p-4 mx-auto mt-6 overflow-hidden"
            style="max-width: 38rem; z-index: 999; position: absolute; left: 0; right: 0"
            >{{ logs }}</pre
        >

        <!-- Editing notification -->
        <div
            v-if="!widgetStore.active && widgetStore.showEditingNotification"
            class="widget-default-style p-6 bg-blue-600 mx-auto text-center text-base mt-6"
            style="
                min-width: 30rem;
                z-index: 998;
                width: fit-content;
                position: absolute;
                left: 0;
                right: 0;
            "
        >
            <span>
                Reopen settings with <span class="bg-blue-800 rounded px-1">{{ overlayKey }}</span>
            </span>
        </div>

        <!-- TODO: Loading animation component -->
        <!-- <loading-animation /> -->
    </div>
</template>

<style scoped>
.widget-default-style {
    background: rgba(21, 23, 31, 0.95);
    border: 1px solid #3c4043;
    border-radius: 0.375rem;
    box-shadow:
        0 10px 15px -3px rgba(0, 0, 0, 0.1),
        0 4px 6px -2px rgba(0, 0, 0, 0.05);
}
</style>
