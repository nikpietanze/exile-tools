import { createApp } from "vue";
import { createPinia } from "pinia";

import "./style.css";
import App from "./App.vue";
import { registry } from "@/components/widgets/WidgetRegistry";

// Import and register widgets
import WidgetMenu from "@/components/widgets/WidgetMenu.vue";

// Register widgets with the registry
registry.register(WidgetMenu as unknown as Parameters<typeof registry.register>[0]);

// Create the Vue app
const app = createApp(App);

// Add Pinia for state management
const pinia = createPinia();
app.use(pinia);

// Mount the app
app.mount("#app");
