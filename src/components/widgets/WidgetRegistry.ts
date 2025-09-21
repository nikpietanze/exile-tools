import type { Component } from "vue";

import type { WidgetSpec } from "@/types/widgets";

type WidgetComponent = Component & { widget: WidgetSpec };

export class WidgetRegistry {
    private widgets: WidgetComponent[] = [];

    register(component: WidgetComponent): void {
        this.widgets.push(component);
    }

    getWidgetComponent(wmType: string): Component | undefined {
        return this.widgets.find(component => component.widget.type === wmType);
    }

    getAllWidgets(): WidgetComponent[] {
        return [...this.widgets];
    }

    getWidgetSpec(wmType: string): WidgetSpec | undefined {
        const component = this.widgets.find(component => component.widget.type === wmType);
        return component?.widget;
    }
}

// Global registry instance
export const registry = new WidgetRegistry();

// Helper function to create widget specifications
export function createWidgetSpec(spec: WidgetSpec): WidgetSpec {
    return spec;
}
