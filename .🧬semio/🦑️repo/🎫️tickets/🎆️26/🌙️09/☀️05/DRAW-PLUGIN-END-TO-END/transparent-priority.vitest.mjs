import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🚀️image-startup/🟦️.tsx"], environment: "jsdom", setupFiles: [fileURLToPath(new URL("./canvas-startup.setup.mjs", import.meta.url))] } });
