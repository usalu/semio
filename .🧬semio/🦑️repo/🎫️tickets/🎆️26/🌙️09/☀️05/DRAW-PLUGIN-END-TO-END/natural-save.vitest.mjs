import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
export default defineConfig({ test: { include: ["**/natural-save-task.test.ts", "**/💾️natural-scope/🟦️.tsx"], environment: "jsdom", setupFiles: [fileURLToPath(new URL("./canvas-startup.setup.mjs", import.meta.url))] } });
