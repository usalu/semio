import { defineConfig } from "vitest/config";
export default defineConfig({ esbuild: { jsx: "automatic" }, test: { include: ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/⌨️roving-tabindex.tsx"], environment: "jsdom", maxWorkers: 1 } });
