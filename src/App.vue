<script setup lang="ts">
import { onMounted } from "vue";

import { useConfigStore } from "@/stores/config";
import { useWidgetStore } from "@/stores/widgets";
import { useIPCStore } from "@/stores/ipc";
import OverlayWindow from "@/components/overlay/OverlayWindow.vue";

// Initialize stores
const configStore = useConfigStore();
const ipcStore = useIPCStore();

// Initialize application
onMounted(async (): Promise<void> => {
    try {
        // Initialize IPC system first
        await ipcStore.init();
        
        // Initialize configuration system
        await configStore.initConfig();
        
        console.warn("Application initialized successfully");
    } catch (error: unknown) {
        console.error("Failed to initialize application:", error);
    }
});
</script>

<template>
    <div id="app" class="text-sm font-mono">
        <OverlayWindow />
    </div>
</template>

<style>
@import url("../style.css");

#app {
    height: 100vh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    justify-content: space-between;
}

#app :focus {
    outline: 0;
}

.layout-column {
    display: flex;
    flex-direction: column;
    height: 100%;
}

/* Custom scrollbar styling to match EE2 */
::-webkit-scrollbar {
    width: 0.875rem;
}

::-webkit-scrollbar-track {
    -webkit-box-shadow: inset 0 0 0.375rem rgba(0, 0, 0, 0.3);
}

::-webkit-scrollbar-thumb {
    -webkit-box-shadow: inset 0 0 0.375rem rgba(0, 0, 0, 0.5);
}

/* Remove spinner from number inputs */
input[type="number"]::-webkit-inner-spin-button,
input[type="number"]::-webkit-outer-spin-button {
    -webkit-appearance: none;
}

/* Base button styling from EE2 */
.btn {
    @apply bg-gray-700;
    @apply px-2 py-1;
    @apply text-gray-400;
    @apply leading-none;
    @apply rounded;
}

.btn-icon {
    @apply text-xs text-gray-600;
}

/* Table styling from EE2 */
.table-stripped tbody tr:nth-child(odd) {
    background: #353f52;
}
</style>
