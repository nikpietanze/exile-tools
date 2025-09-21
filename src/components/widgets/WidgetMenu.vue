<script setup lang="ts">
import { computed } from "vue";

import type { WidgetMenu } from "@/types/widgets";
import { createWidgetSpec } from "@/components/widgets/WidgetRegistry";
import Button from "@/components/ui/Button.vue";
import Card from "@/components/ui/Card.vue";
import CardContent from "@/components/ui/CardContent.vue";

interface Props {
    config: WidgetMenu;
}

defineProps<Props>();

// TODO: Implement proper menu functionality
const menuItems = computed(() => [
    { label: "Price Check", action: "price-check", enabled: true },
    { label: "Settings", action: "settings", enabled: true },
    { label: "Item Search", action: "item-search", enabled: true },
    { label: "Stash Search", action: "stash-search", enabled: true },
    { label: "Timer", action: "timer", enabled: true },
]);

const handleMenuClick = (action: string): void => {
    console.warn(`TODO: Handle menu action: ${action}`);
    // TODO: Create appropriate widget based on action
};
</script>

<script lang="ts">
// Widget specification for registration
export default {
    widget: createWidgetSpec({
        type: "widget-menu",
        instances: "single",
        trNameKey: "widget_menu",
        initInstance: (): WidgetMenu => ({
            wmId: 1,
            wmType: "widget-menu",
            wmTitle: "Main Menu",
            wmWants: "show",
            wmZorder: 1,
            wmFlags: [],
            anchor: { pos: "tl", x: 50, y: 50 },
            alwaysShow: true,
        }),
    }),
};
</script>

<template>
    <Card class="w-64">
        <CardContent class="p-4">
            <h3 class="text-lg font-semibold mb-4 text-center">Exile Tools</h3>

            <div class="space-y-2">
                <Button
                    v-for="item in menuItems"
                    :key="item.action"
                    :disabled="!item.enabled"
                    variant="outline"
                    class="w-full justify-start"
                    @click="handleMenuClick(item.action)"
                >
                    {{ item.label }}
                </Button>
            </div>
        </CardContent>
    </Card>
</template>
