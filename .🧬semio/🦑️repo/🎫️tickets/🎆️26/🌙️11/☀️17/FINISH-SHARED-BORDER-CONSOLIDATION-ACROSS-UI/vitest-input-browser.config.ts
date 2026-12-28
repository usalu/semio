import { defineConfig } from "vitest/config";
export default defineConfig({ root: import.meta.dirname, server: { fs: { strict: false } }, test: { cache: false, include: ["input-panel-browser.test.tsx"], environment: "jsdom", testTimeout: 45000 } });
