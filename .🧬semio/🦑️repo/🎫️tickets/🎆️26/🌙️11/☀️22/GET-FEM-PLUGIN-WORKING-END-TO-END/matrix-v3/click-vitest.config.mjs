import { defineConfig } from "vitest/config";
const e = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
export default defineConfig({ root: "C:/semio", test: { environment: "jsdom", include: [e + "🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️gesture-sample-lane/🟦️.ts", e + "🧪️tests/🎯️input-ledger/🟦️.ts", e + "🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract/🟦️.tsx"], exclude: ["**/node_modules/**", ".cache/**"], testTimeout: 60000 } });
