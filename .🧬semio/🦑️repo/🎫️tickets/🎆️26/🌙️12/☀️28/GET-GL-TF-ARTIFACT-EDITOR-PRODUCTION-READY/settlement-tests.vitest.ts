import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/settlements.test.ts"], environment: "jsdom", maxWorkers: 1 } });
