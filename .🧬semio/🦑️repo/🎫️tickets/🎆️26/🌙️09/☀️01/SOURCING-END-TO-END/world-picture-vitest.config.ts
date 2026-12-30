import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
export default defineConfig({ root, test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🖼️picture/*.test.tsx"], environment: "jsdom", maxWorkers: 1 } });
