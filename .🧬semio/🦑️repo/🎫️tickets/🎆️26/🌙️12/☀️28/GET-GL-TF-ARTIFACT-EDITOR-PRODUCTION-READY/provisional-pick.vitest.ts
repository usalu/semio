import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🎯️drawn-instance/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/⌨️menu-key/🟦️.tsx"], environment: "jsdom", maxWorkers: 1, pool: "threads" } });
