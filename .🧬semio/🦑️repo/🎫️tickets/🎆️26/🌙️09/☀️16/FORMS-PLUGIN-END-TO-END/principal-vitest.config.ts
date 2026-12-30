import { defineConfig } from "vitest/config";
import { resolve } from "node:path";
export default defineConfig({ root: process.cwd(), cacheDir: resolve(import.meta.dir, "🗑️generated/principal-vite"), test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️pending-inputs/🧪️tests/🧩️field.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️pending-inputs/🧪️tests/🧩️select.tsx"], maxWorkers: 1 } });
