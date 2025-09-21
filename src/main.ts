import { createApp } from "vue";
import { createPinia } from "pinia";
import "./style.css";
import App from "./App.vue";

// Create the Vue app
const app = createApp(App);

// Add Pinia for state management
const pinia = createPinia();
app.use(pinia);

// Mount the app
app.mount("#app");
