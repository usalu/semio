import { defineConfig } from "vitest/config";
export default defineConfig({
  root: "C:/semio/🧰️framework/🔨️modules/🖱️ui",
  test: { environment: "jsdom", include: ["🧱️elements/🌳️Tree/🧪️tests/⌨️window-boundary.test.ts", "🧱️elements/🌳️Tree/🧪️tests/⌨️roving-tabindex.tsx"] },
});
