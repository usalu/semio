import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const ui = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🔨️modules/🖱️ui");

/** 🧪️ Shared tabs, anchored panels and frame geometry. */
export default defineConfig({
  root: ui,
  test: { include: ["🧱️elements/📨️UIDialog/🧪️tests/**/*.{ts,tsx}", "🧱️elements/💬️Dialog/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🌳️Tree/🧪️tests/**/*.tsx", "🧱️elements/🌳️Tree/🧪️tests/⌨️window-boundary.test.ts", "🧱️elements/🌳️Tree/🧪️tests/🔎️search/🟦️.ts", "🧱️elements/🔀️Toggle/🧪️tests/**/*.tsx", "🧱️elements/📑️Tabs/🧪️tests/🧩️component/*.tsx", "🧱️elements/🗂️WindowChrome/*.test.ts", "🧱️elements/🔲️WindowFrame/**/*.test.ts", "🧱️elements/🎚️Slider/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🗂️WindowChrome/**/*.test.tsx", "🧱️elements/🗂️WindowChrome/🧪️tests/🧩️component/*.tsx", "🧱️elements/🖼️Panel/🧪️tests/**/*.{ts,tsx}", "🧱️elements/🧭️PanelTabBar/🧪️tests/**/🟦️.{ts,tsx}", "🧱️elements/🧭️PanelTabBar/*.test.{ts,tsx}"], exclude: ["**/node_modules/**", "**/🧪️owned-locale-detector-retirement/*/**"], environment: "jsdom", setupFiles: [resolve(ui, "🧪️tests/🧹️react-environment/🟦️.ts")], testTimeout: 30000 },
});
