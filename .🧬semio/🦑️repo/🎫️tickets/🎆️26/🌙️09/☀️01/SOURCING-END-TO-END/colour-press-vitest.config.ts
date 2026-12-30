import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
export default defineConfig({ root: fileURLToPath(new URL("../../../../../../../", import.meta.url)), test: { include: [], includeSource: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx"], environment: "jsdom", testNamePattern: "continuous presses.*colour", maxWorkers: 1 } });
