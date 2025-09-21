/* eslint-disable no-unused-vars */
import { defineStore } from "pinia";
import { reactive, shallowRef, toRaw } from "vue";
import isDeepEqual from "fast-deep-equal";

import type { Widget } from "@/types/widgets";
import { useIPCStore } from "@/stores/ipc";

// Add missing dependency
// TODO: Install fast-deep-equal

export enum TipsFrequency {
    Always = 1,
    MoreOften = 2,
    Normal = 3,
    Rarely = 4,
    VeryRarely = 5,
    Never = 6,
}

export interface Config {
    configVersion: number;
    leagueId?: string;
    overlayKey: string;
    overlayBackground: string;
    overlayBackgroundClose: boolean;
    restoreClipboard: boolean;
    commands: Array<{
        text: string;
        hotkey: string | null;
        send: boolean;
    }>;
    clientLog: string | null;
    gameConfig: string | null;
    windowTitle: string;
    logKeys: boolean;
    accountName: string;
    stashScroll: boolean;
    language: "en" | "ru" | "cmn-Hant" | "ko" | "ja" | "de" | "es" | "pt";
    preferredTradeSite: "default" | "www";
    realm: "pc-ggg" | "pc-garena";
    widgets: Widget[];
    fontSize: number;
    showAttachNotification: boolean;
    overlayAlwaysClose: boolean;
    enableAlphas: boolean;
    alphas: [];
    tipsFrequency: TipsFrequency;
}

export const defaultConfig = (): Config => ({
    configVersion: 27,
    overlayKey: "Shift + Space",
    overlayBackground: "rgba(129, 139, 149, 0.15)",
    overlayBackgroundClose: true,
    overlayAlwaysClose: false,
    restoreClipboard: false,
    showAttachNotification: true,
    commands: [
        {
            text: "/hideout",
            hotkey: "F5",
            send: true,
        },
        {
            text: "/exit",
            hotkey: "F9",
            send: true,
        },
        {
            text: "@last ty",
            hotkey: "F6",
            send: true,
        },
        {
            text: "/remaining",
            hotkey: null,
            send: true,
        },
    ],
    clientLog: null,
    gameConfig: null,
    windowTitle: "Path of Exile 2",
    logKeys: false,
    accountName: "",
    stashScroll: true,
    language: "en",
    preferredTradeSite: "default",
    realm: "pc-ggg",
    widgets: [],
    fontSize: 16,
    enableAlphas: false,
    alphas: [],
    tipsFrequency: TipsFrequency.Normal,
});

export const useConfigStore = defineStore("config", () => {
    const config = shallowRef<Config>(defaultConfig());
    const lastSavedConfig = shallowRef<Config | null>(null);
    const ipcStore = useIPCStore();

    const updateConfig = (updates: Config): void => {
        config.value = reactive(JSON.parse(JSON.stringify(updates)));

        // Apply font size to document (from original EE2)
        if (typeof document !== "undefined") {
            document.documentElement.style.fontSize = `${config.value.fontSize}px`;
        }
    };

    const saveConfig = async (opts?: { isTemporary: boolean }): Promise<void> => {
        const rawConfig = toRaw(config.value);

        // Don't save while exclusive widget is showing (from original logic)
        if (rawConfig.widgets.some(w => w.wmZorder === "exclusive" && w.wmWants === "show")) {
            return;
        }

        // Only save if config actually changed
        if (!isDeepEqual(rawConfig, lastSavedConfig.value)) {
            lastSavedConfig.value = JSON.parse(JSON.stringify(rawConfig));
            
            // Save via Tauri IPC
            await ipcStore.saveConfig(
                JSON.stringify(config.value),
                opts?.isTemporary ?? false,
            );
        }
    };

    const initConfig = async (): Promise<void> => {
        // Set up config change listeners
        await ipcStore.addEventListener<{ contents: string }>("config_changed", (e) => {
            lastSavedConfig.value = JSON.parse(e.contents);
            updateConfig(JSON.parse(e.contents));
        });

        // Load config from backend
        const contents = await ipcStore.getConfig();
        if (!contents) {
            updateConfig(defaultConfig());
            return;
        }

        let loadedConfig: Config;
        try {
            loadedConfig = JSON.parse(contents);
        } catch {
            updateConfig(defaultConfig());
            await saveConfig({ isTemporary: true });
            return;
        }

        updateConfig(loadedConfig);
    };

    const getWidget = <T extends Widget>(type: string): T | undefined => {
        return config.value.widgets.find(w => w.wmType === type) as T | undefined;
    };

    return {
        config,
        lastSavedConfig,
        updateConfig,
        saveConfig,
        initConfig,
        getWidget,
    };
});
