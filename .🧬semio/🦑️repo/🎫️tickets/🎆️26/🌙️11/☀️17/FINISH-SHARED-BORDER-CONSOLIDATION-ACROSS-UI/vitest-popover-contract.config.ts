import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const ui = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🔨️modules/🖱️ui");

/** 🧪️ Shared tabs, anchored panels and frame geometry. */
export default defineConfig({
  root: ui,
  test: { globals: true, include: ["🧱️elements/🗨️Popover/🧪️tests/🧩️component/*.tsx", "🧱️elements/💬️Dialog/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🗂️WindowChrome/*.test.ts", "🧱️elements/🗂️WindowChrome/**/*.test.tsx"], exclude: ["**/node_modules/**", "**/🧪️owned-locale-detector-retirement/*/**"], environment: "jsdom", setupFiles: [resolve(ui, "🧪️tests/🧹️react-environment/🟦️.ts")], testTimeout: 30000 },
});
