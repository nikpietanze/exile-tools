import js from "@eslint/js";
import typescript from "@typescript-eslint/eslint-plugin";
import typescriptParser from "@typescript-eslint/parser";
import vue from "eslint-plugin-vue";
import vueParser from "vue-eslint-parser";
import prettier from "eslint-plugin-prettier";

export default [
    js.configs.recommended,

    // TypeScript files
    {
        files: ["**/*.ts", "**/*.tsx"],
        languageOptions: {
            parser: typescriptParser,
            parserOptions: {
                ecmaVersion: 2024,
                sourceType: "module",
                project: "./tsconfig.json",
            },
            globals: {
                console: "readonly",
                window: "readonly",
                document: "readonly",
            },
        },
        plugins: {
            "@typescript-eslint": typescript,
            prettier: prettier,
        },
        rules: {
            // TypeScript strict rules
            "@typescript-eslint/no-explicit-any": "error",
            "@typescript-eslint/no-unused-vars": [
                "error",
                {
                    argsIgnorePattern: "^_",
                    varsIgnorePattern: "^_",
                },
            ],
            "@typescript-eslint/prefer-nullish-coalescing": "error",
            "@typescript-eslint/prefer-optional-chain": "error",
            "@typescript-eslint/no-non-null-assertion": "error",
            "@typescript-eslint/consistent-type-imports": [
                "error",
                { prefer: "type-imports" },
            ],
            "@typescript-eslint/consistent-type-definitions": ["error", "interface"],
            "@typescript-eslint/array-type": ["error", { default: "array-simple" }],

            // General code quality
            "no-console": "off", // Allow console in development
            "no-debugger": "error",
            "prefer-const": "error",
            "no-var": "error",
            "object-shorthand": "error",
            "prefer-template": "error",
            "prefer-arrow-callback": "error",
            "eqeqeq": ["error", "always"],
            "curly": ["error", "all"],
            "quotes": ["error", "double", { avoidEscape: true }],
            "semi": ["error", "always"],

            // Prettier integration
            "prettier/prettier": "error",
        },
    },

    // Vue files
    {
        files: ["**/*.vue"],
        languageOptions: {
            parser: vueParser,
            parserOptions: {
                parser: typescriptParser,
                ecmaVersion: 2024,
                sourceType: "module",
                project: "./tsconfig.json",
                extraFileExtensions: [".vue"],
            },
            globals: {
                console: "readonly",
                window: "readonly",
                document: "readonly",
            },
        },
        plugins: {
            vue: vue,
            "@typescript-eslint": typescript,
            prettier: prettier,
        },
        rules: {
            // Vue 3 recommended rules
            "vue/multi-word-component-names": ["error", { 
                ignores: ["Button", "Card", "Widget"] 
            }],
            "vue/component-name-in-template-casing": ["error", "PascalCase"],
            "vue/component-definition-name-casing": ["error", "PascalCase"],
            "vue/custom-event-name-casing": ["error", "camelCase"],
            "vue/no-v-html": "error",
            "vue/prefer-true-attribute-shorthand": "error",
            "vue/block-order": [
                "error",
                {
                    order: ["script", "template", "style"],
                },
            ],

            // TypeScript rules for Vue
            "@typescript-eslint/no-explicit-any": "error",
            "@typescript-eslint/no-unused-vars": [
                "error",
                {
                    argsIgnorePattern: "^_",
                    varsIgnorePattern: "^_",
                },
            ],

            // Code style
            "quotes": ["error", "double", { avoidEscape: true }],
            "semi": ["error", "always"],

            // General rules
            "no-console": "off", // Allow console in development
            "no-debugger": "error",
            "prefer-const": "error",

            // Prettier integration
            "prettier/prettier": "error",
        },
    },

    // Configuration files
    {
        files: ["*.config.js", "*.config.mjs"],
        languageOptions: {
            ecmaVersion: 2024,
            sourceType: "module",
            globals: {
                module: "readonly",
                require: "readonly",
                process: "readonly",
                __dirname: "readonly",
                exports: "readonly",
            },
        },
        rules: {
            // Allow require in config files
            "import/no-default-export": "off",
            "no-undef": "off",
        },
    },

    // Ignore patterns
    {
        ignores: [
            "dist/**/*",
            "src-tauri/target/**/*",
            "node_modules/**/*",
            "*.min.js",
            "coverage/**/*",
            "vite.config.ts", // Has different TS project settings
        ],
    },
];