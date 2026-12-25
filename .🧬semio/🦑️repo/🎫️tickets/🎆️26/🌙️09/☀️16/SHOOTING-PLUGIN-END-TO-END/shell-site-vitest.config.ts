import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: resolve(process.env.SEMIO_TEST_ROOT ?? resolve(import.meta.dirname, "../../../../../../.."), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"),
  esbuild: { jsx: "automatic" },
  test: { include: ["🌐️World3dHost/🧪️tests/📐️glb-outline/🟦️.ts", "🏛️ShellHost/🏗️dock-assembly/🧱️dock-model-and-persistence/🧪️tests/🟦️.test.ts", "🏛️ShellHost/🛟️browser-recovery/🧪️tests/🟦️.test.tsx", "🌐️World3dHost/🧪️tests/🪟️surface-look/🟦️.tsx", "🔎️ShellSearch/🧪️tests/🧩️component/🟦️.tsx"], environment: "jsdom" },
});
