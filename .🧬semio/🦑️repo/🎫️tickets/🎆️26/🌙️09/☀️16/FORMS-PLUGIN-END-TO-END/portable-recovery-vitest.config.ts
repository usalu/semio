import { defineConfig } from "vitest/config";

export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🔁️notice-retry/🟦️.tsx"], environment: "node", maxWorkers: 1, fileParallelism: false } });
