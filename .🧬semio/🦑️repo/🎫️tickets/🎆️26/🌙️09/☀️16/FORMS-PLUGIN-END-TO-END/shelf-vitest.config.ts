import { defineConfig } from "vitest/config";
import { resolve } from "node:path";
export default defineConfig({ root: process.cwd(), cacheDir: resolve(import.meta.dir, "🗑️generated/vite"), test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🧪️tests/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🧪️tests/shelf-reload.test.ts"], maxWorkers: 1 } });
