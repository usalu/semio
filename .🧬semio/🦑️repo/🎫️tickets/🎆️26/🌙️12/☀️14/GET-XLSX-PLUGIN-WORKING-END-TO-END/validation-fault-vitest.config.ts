import { defineConfig } from "vitest/config";
export default defineConfig({ root: process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/🧪️fault-notices", test: { include: ["🟦️.ts"], environment: "jsdom", maxWorkers: 1 } });
