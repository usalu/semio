import { defineConfig } from "vitest/config";

export default defineConfig({ test: { include: [
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/📤️segmented-download/🧪️tests/🟦️.test.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗞️wgpu-typed-operation-reply/🟦️.ts"
], maxWorkers: 1 } });
