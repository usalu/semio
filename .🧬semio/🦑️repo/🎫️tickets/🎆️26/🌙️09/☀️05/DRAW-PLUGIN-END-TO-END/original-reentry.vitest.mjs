import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖼️original-cap/🟦️.ts"], environment: "jsdom", setupFiles: [fileURLToPath(new URL("./canvas-startup.setup.mjs", import.meta.url))] } });
