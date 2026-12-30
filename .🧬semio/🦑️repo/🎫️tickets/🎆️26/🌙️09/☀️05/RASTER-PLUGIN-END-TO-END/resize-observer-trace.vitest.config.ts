import { defineConfig } from "vitest/config";
export default defineConfig({ test: { environment: "jsdom", include: ["**/site/resize-observer-trace.test.ts"] } });
