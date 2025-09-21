<script setup lang="ts">
import { ref, onMounted } from "vue";

import { getVersion } from "@tauri-apps/api/app";
import { getTauriVersion, platform } from "@tauri-apps/api/os";

// Reactive state
const version = ref<string>("0.1.0");
const tauriVersion = ref<string>("Unknown");
const overlayEnabled = ref<boolean>(false);
const currentPlatform = ref<string>("Unknown");

// Load app information
onMounted(async (): Promise<void> => {
    try {
        version.value = await getVersion();
        tauriVersion.value = await getTauriVersion();
        currentPlatform.value = await platform();
    } catch (error: unknown) {
        console.error("Failed to load app information:", error);
    }
});

// Event handlers
const toggleOverlay = (): void => {
    overlayEnabled.value = !overlayEnabled.value;
    // TODO: Implement overlay toggle

    console.warn("Overlay toggled:", overlayEnabled.value);
};

const openSettings = (): void => {
    // TODO: Implement settings window

    console.warn("Settings clicked");
};
</script>

<template>
    <div id="app" class="min-h-screen bg-gray-900 text-white">
        <!-- Header -->
        <header class="bg-gray-800 border-b border-gray-700 px-6 py-4">
            <div class="flex items-center justify-between">
                <div class="flex items-center space-x-4">
                    <img src="/icon.png" alt="Exile Tools" class="w-8 h-8" />
                    <h1 class="text-xl font-bold">Exile Tools</h1>
                    <span class="text-sm text-gray-400">v{{ version }}</span>
                </div>

                <div class="flex items-center space-x-4">
                    <button
                        @click="toggleOverlay"
                        class="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-sm font-medium transition-colors"
                    >
                        {{ overlayEnabled ? "Hide Overlay" : "Show Overlay" }}
                    </button>

                    <button
                        @click="openSettings"
                        class="p-2 text-gray-400 hover:text-white transition-colors"
                    >
                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"
                            ></path>
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                            ></path>
                        </svg>
                    </button>
                </div>
            </div>
        </header>

        <!-- Main Content -->
        <main class="flex-1 p-6">
            <div class="max-w-4xl mx-auto">
                <!-- Welcome Section -->
                <div class="bg-gray-800 rounded-lg p-6 mb-6">
                    <h2 class="text-2xl font-bold mb-4 text-blue-400">Welcome to Exile Tools</h2>
                    <p class="text-gray-300 mb-4">
                        A native, cross-platform toolset for Path of Exile 2 with perfect Linux
                        support.
                    </p>

                    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                        <div class="bg-gray-700 rounded-md p-4">
                            <h3 class="font-semibold text-green-400 mb-2">Price Checking</h3>
                            <p class="text-sm text-gray-300">
                                Real-time item price analysis using official trade APIs
                            </p>
                        </div>

                        <div class="bg-gray-700 rounded-md p-4">
                            <h3 class="font-semibold text-green-400 mb-2">Native Overlays</h3>
                            <p class="text-sm text-gray-300">
                                True overlay support on all platforms, including Wayland
                            </p>
                        </div>

                        <div class="bg-gray-700 rounded-md p-4">
                            <h3 class="font-semibold text-green-400 mb-2">Cross-Platform</h3>
                            <p class="text-sm text-gray-300">
                                Native performance on Linux, Windows, and macOS
                            </p>
                        </div>
                    </div>
                </div>

                <!-- Status Section -->
                <div class="bg-gray-800 rounded-lg p-6">
                    <h3 class="text-lg font-semibold mb-4">System Status</h3>

                    <div class="space-y-3">
                        <div class="flex items-center justify-between">
                            <span class="text-gray-300">Platform</span>
                            <span class="text-green-400">{{ currentPlatform }}</span>
                        </div>

                        <div class="flex items-center justify-between">
                            <span class="text-gray-300">Tauri Version</span>
                            <span class="text-green-400">{{ tauriVersion }}</span>
                        </div>

                        <div class="flex items-center justify-between">
                            <span class="text-gray-300">Clipboard Monitoring</span>
                            <span class="text-yellow-400">Ready</span>
                        </div>

                        <div class="flex items-center justify-between">
                            <span class="text-gray-300">Overlay System</span>
                            <span class="text-yellow-400">Initializing</span>
                        </div>
                    </div>
                </div>
            </div>
        </main>
    </div>
</template>
