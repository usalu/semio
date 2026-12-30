import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ['🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.test.tsx'], environment: "jsdom", maxWorkers: 1 } });
