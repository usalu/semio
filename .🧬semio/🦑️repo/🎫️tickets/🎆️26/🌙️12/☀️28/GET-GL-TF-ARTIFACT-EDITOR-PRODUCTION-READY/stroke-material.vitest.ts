import { defineConfig } from "vitest/config";
export default defineConfig({ test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🧶️surface-material/🧪️tests/🟦️.test.ts"], environment: "jsdom", maxWorkers: 1, pool: "threads" } });
