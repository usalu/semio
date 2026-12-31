import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
export default defineConfig({ test: { include: ["**/🚀️image-startup/🟦️.tsx", "**/🖼️original-cap/🟦️.ts", "**/🗂️layer-contract/🟦️.test.ts"], environment: "jsdom", setupFiles: [fileURLToPath(new URL("./canvas-startup.setup.mjs", import.meta.url))] } });
