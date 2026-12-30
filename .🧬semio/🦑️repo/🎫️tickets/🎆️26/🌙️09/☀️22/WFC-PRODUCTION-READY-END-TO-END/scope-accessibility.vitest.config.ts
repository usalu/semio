import { resolve } from "node:path";
import { defineConfig } from "vitest/config";
export default defineConfig({ cacheDir: resolve(import.meta.dirname, "🗑️generated/scope-accessibility-vitest"), esbuild: { jsx: "automatic" }, test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🧪️tests/🟦️.tsx"], maxWorkers: 1 } });
