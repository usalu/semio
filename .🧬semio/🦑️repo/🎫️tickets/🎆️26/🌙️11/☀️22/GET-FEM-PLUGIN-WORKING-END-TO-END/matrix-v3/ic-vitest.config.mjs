import { defineConfig } from "vitest/config";
const e = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
export default defineConfig({ root: "C:/semio", test: { environment: "jsdom", include: [e + "🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract/🟦️.tsx"], testTimeout: 60000 } });
