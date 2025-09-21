/** @type {import("prettier").Config} */
export default {
    // Print width - try to wrap lines that exceed this
    printWidth: 100,

    // Use 4 spaces for indentation
    tabWidth: 4,
    useTabs: false,

    // Semicolons and quotes
    semi: true,
    singleQuote: false,
    quoteProps: "as-needed",

    // Trailing commas help with git diffs
    trailingComma: "es5",

    // Bracket spacing
    bracketSpacing: true,
    bracketSameLine: false,

    // Arrow function parentheses
    arrowParens: "avoid",

    // Line endings - use LF for consistency across platforms
    endOfLine: "lf",

    // Vue-specific options
    vueIndentScriptAndStyle: false,

    // Embedded language formatting
    embeddedLanguageFormatting: "auto",

    // HTML whitespace sensitivity
    htmlWhitespaceSensitivity: "css",

    // Prose wrap for markdown
    proseWrap: "preserve",

    // Override for specific file types
    overrides: [
        {
            files: "*.vue",
            options: {
                parser: "vue",
            },
        },
        {
            files: ["*.json", "*.jsonc"],
            options: {
                printWidth: 120,
            },
        },
        {
            files: "*.md",
            options: {
                printWidth: 120,
                proseWrap: "always",
            },
        },
        {
            files: "*.{yaml,yml}",
            options: {
                tabWidth: 4,
            },
        },
    ],
};
