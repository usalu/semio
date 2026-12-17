import { defineConfig } from "vitest/config";
export default defineConfig({ test: { environment: "jsdom", include: ["**/named-check-in.test.tsx"], fileParallelism: false } });
