import { defineConfig } from "vitest/config";
import { resolve } from "node:path";
export default defineConfig({ root: process.cwd(), cacheDir: resolve(import.meta.dir, "🗑️generated/library-vite"), test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/👯️twin-documents/🟦️.tsx"], maxWorkers: 1 } });
