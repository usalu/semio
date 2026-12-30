import { resolve } from "node:path";
import { defineConfig } from "vitest/config";
export default defineConfig({cacheDir:resolve(import.meta.dirname,"🗑️generated/document-size-vitest"),esbuild:{jsx:"automatic"},test:{environment:"jsdom",include:["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/📏️document-size.ts"],maxWorkers:1}});
