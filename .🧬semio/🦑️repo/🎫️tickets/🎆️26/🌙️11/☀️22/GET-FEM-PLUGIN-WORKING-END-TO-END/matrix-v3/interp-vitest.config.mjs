import { defineConfig } from "vitest/config";
export default defineConfig({ root: "C:/semio", define: { "import.meta.vitest": "undefined" }, test: { environment: "jsdom", includeSource: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx"], include: [], exclude: ["**/node_modules/**", ".cache/**"], testTimeout: 120000 } });
