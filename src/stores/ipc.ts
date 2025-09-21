import { defineStore } from "pinia";
import { ref, shallowRef } from "vue";
import { invoke, listen } from "@tauri-apps/api/tauri";
import type { UnlistenFn } from "@tauri-apps/api/event";

// Types for Tauri IPC
export interface TauriCommand {
    name: string;
    payload?: unknown;
}

export interface TauriEvent {
    name: string;
    payload?: unknown;
}

// Host state management
export interface HostState {
    version: string;
    updater: UpdateInfo;
    contents: string | null;
}

export interface UpdateInfo {
    state: "initial" | "checking-for-update" | "update-available" | "update-downloaded";
}

export const useIPCStore = defineStore("ipc", () => {
    // State
    const logs = shallowRef<string>("");
    const version = shallowRef<string>("0.0.0");
    const updateInfo = shallowRef<UpdateInfo>({ state: "initial" });
    const isConnected = ref<boolean>(false);
    const eventListeners = new Map<string, UnlistenFn>();

    // Core IPC functions
    const sendCommand = async <T = unknown>(name: string, payload?: unknown): Promise<T> => {
        try {
            return await invoke<T>(name, payload ? { payload } : {});
        } catch (error) {
            console.error(`Failed to send command ${name}:`, error);
            throw error;
        }
    };

    const addEventListener = async <T = unknown>(
        eventName: string,
        callback: (payload: T) => void,
    ): Promise<void> => {
        // Remove existing listener if any
        if (eventListeners.has(eventName)) {
            const unlisten = eventListeners.get(eventName);
            if (unlisten) {
                unlisten();
            }
        }

        // Add new listener
        const unlisten = await listen<T>(eventName, (event) => {
            callback(event.payload);
        });

        eventListeners.set(eventName, unlisten);
    };

    const removeEventListener = (eventName: string): void => {
        const unlisten = eventListeners.get(eventName);
        if (unlisten) {
            unlisten();
            eventListeners.delete(eventName);
        }
    };

    // Configuration management
    const getConfig = async (): Promise<string | null> => {
        try {
            const hostState = await sendCommand<HostState>("get_config");
            version.value = hostState.version;
            updateInfo.value = hostState.updater;
            return hostState.contents;
        } catch (error) {
            console.error("Failed to get config:", error);
            return null;
        }
    };

    const saveConfig = async (contents: string, isTemporary = false): Promise<void> => {
        await sendCommand("save_config", { contents, isTemporary });
    };

    const updateHostConfig = async (config: unknown): Promise<void> => {
        await sendCommand("update_host_config", config);
    };

    // File operations
    const importFile = async (fileName: string, fileData: Uint8Array): Promise<string> => {
        return await sendCommand<string>("import_file", { fileName, fileData });
    };

    // Proxy for external HTTP requests
    const proxyFetch = async (url: string, options?: RequestInit): Promise<Response> => {
        const result = await sendCommand<{
            status: number;
            headers: Record<string, string>;
            body: string;
        }>("proxy_fetch", { url, options });

        return new Response(result.body, {
            status: result.status,
            headers: result.headers,
        });
    };

    // System information
    const getSystemInfo = async (): Promise<{
        platform: string;
        version: string;
        isElectron: boolean;
    }> => {
        return await sendCommand("get_system_info");
    };

    // Initialize IPC system
    const init = async (): Promise<void> => {
        try {
            // Set up core event listeners
            await addEventListener<{ message: string }>("log_entry", (entry) => {
                logs.value += entry.message;
            });

            await addEventListener<UpdateInfo>("updater_state", (info) => {
                updateInfo.value = info;
            });

            // TODO: Add more event listeners as needed
            isConnected.value = true;
        } catch (error) {
            console.error("Failed to initialize IPC:", error);
            isConnected.value = false;
        }
    };

    // Cleanup function
    const cleanup = (): void => {
        for (const [eventName, unlisten] of eventListeners) {
            unlisten();
        }
        eventListeners.clear();
    };

    return {
        // State
        logs,
        version,
        updateInfo,
        isConnected,

        // Core IPC
        sendCommand,
        addEventListener,
        removeEventListener,

        // Config management
        getConfig,
        saveConfig,
        updateHostConfig,

        // File operations
        importFile,

        // Network
        proxyFetch,

        // System
        getSystemInfo,

        // Lifecycle
        init,
        cleanup,
    };
});