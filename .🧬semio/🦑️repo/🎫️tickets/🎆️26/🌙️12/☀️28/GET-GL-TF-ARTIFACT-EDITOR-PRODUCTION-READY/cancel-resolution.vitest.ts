import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🧪️tests/cancel-resolution.test.tsx"], environment: "jsdom", maxWorkers: 1, pool: "threads" } });
