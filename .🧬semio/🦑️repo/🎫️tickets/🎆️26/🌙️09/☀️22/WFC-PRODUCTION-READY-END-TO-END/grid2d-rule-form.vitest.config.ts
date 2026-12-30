import { resolve } from "node:path";
import { defineConfig } from "vitest/config";
export default defineConfig({ cacheDir: resolve(import.meta.dirname, "🗑️generated/grid2d-form-vitest"), esbuild: { jsx: "automatic" }, test: { environment: "jsdom", include: [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/grid2d-rule-form.test.tsx"], maxWorkers: 1 } });
