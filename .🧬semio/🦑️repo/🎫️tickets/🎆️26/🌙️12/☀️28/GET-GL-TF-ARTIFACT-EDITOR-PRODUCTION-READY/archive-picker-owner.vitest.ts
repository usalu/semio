import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/archive-picker-owner.test.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/kept-open.test.ts"], environment: "jsdom", maxWorkers: 1, pool: "threads" } });
