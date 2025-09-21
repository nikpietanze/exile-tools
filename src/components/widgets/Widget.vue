<script setup lang="ts">
import { computed, inject } from "vue";

import type { Widget, WidgetManager } from "@/types/widgets";
import { cn } from "@/lib/utils";

interface Props {
    config: Widget;
    class?: string;
}

const props = defineProps<Props>();

// Inject widget manager
const wm = inject<WidgetManager>("wm");
if (!wm) {
    throw new Error("Widget must be used within WidgetManager context");
}

// Computed properties
const isVisible = computed(() => wm.isVisible(props.config.wmId));
const zIndex = computed(() => {
    if (props.config.wmZorder === "exclusive") {
        return 9999;
    }
    if (typeof props.config.wmZorder === "number") {
        return 100 + props.config.wmZorder;
    }
    return 100;
});

const widgetClass = computed(() =>
    cn(
        "widget-default-style",
        "absolute",
        "pointer-events-auto",
        {
            "invisible pointer-events-none": !isVisible.value,
        },
        props.class
    )
);

// Widget actions
const closeWidget = (): void => {
    wm.hide(props.config.wmId);
};

const bringToTop = (): void => {
    wm.bringToTop(props.config.wmId);
};
</script>

<template>
    <div
        :id="`widget-${config.wmId}`"
        :class="widgetClass"
        :style="{ zIndex }"
        @mousedown="bringToTop"
    >
        <slot :widget="config" :close="closeWidget" :bring-to-top="bringToTop" />
    </div>
</template>

<style scoped>
.widget-default-style {
    /* Base widget styling from original EE2 */
    background: rgba(21, 23, 31, 0.95);
    border: 1px solid #3c4043;
    border-radius: 0.375rem;
    box-shadow:
        0 10px 15px -3px rgba(0, 0, 0, 0.1),
        0 4px 6px -2px rgba(0, 0, 0, 0.05);
}
</style>
