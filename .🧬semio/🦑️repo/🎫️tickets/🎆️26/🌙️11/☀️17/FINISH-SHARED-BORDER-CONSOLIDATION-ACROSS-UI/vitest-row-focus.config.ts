import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const ui = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🔨️modules/🖱️ui");

/** 🧪️ Shared tabs, anchored panels and frame geometry. */
export default defineConfig({
  root: ui,
  resolve: { alias: { "bun:test": "vitest" } },
  test: { globals: true, include: ["🧱️elements/🪢️SharedBorderRow/*.test.{ts,tsx}", "🧱️elements/🗂️WindowChrome/**/*.test.{ts,tsx}", "🧱️elements/📜️Scrollable/🧪️tests/**/*.tsx", "🧱️elements/📜️Scrollable/*.test.{ts,tsx}"], exclude: ["**/node_modules/**", "**/🧪️owned-locale-detector-retirement/*/**"], environment: "jsdom", setupFiles: [resolve(ui, "🧪️tests/🧹️react-environment/🟦️.ts")], testTimeout: 30000 },
});
