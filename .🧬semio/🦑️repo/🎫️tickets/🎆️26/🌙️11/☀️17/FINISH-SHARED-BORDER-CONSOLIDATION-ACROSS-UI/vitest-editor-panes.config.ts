import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const ui = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🔨️modules/🖱️ui");

/** 🧪️ Ticket-local UI test config: jsdom with the repo's React test environment, bypassing the broken runner. */
export default defineConfig({
  root: ui,
  test: { include: ["🧱️elements/📜️Scrollable/🧪️tests/*.test.ts","🔨️modules/🪟️window-pane-exclusivity/**/*.test.ts","🧱️elements/📌️WindowPane/🧪️tests/**/🟦️.tsx","🧱️elements/🪟️Window/🧪️tests/**/🟦️.tsx","🧱️elements/🗂️WindowChrome/*.test.ts", "🧱️elements/🔲️WindowFrame/**/*.test.ts", "🧱️elements/🎚️Slider/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🗂️WindowChrome/**/*.test.tsx", "🧱️elements/🗂️WindowChrome/🧪️tests/🧩️component/*.tsx", "🧱️elements/🖼️Panel/🧪️tests/**/*.{ts,tsx}", "🧱️elements/🧭️PanelTabBar/🧪️tests/**/🟦️.{ts,tsx}", "🧱️elements/🧭️PanelTabBar/*.test.tsx"], exclude: ["**/node_modules/**", "**/🧪️owned-locale-detector-retirement/*/**"], environment: "jsdom", setupFiles: [resolve(ui, "🧪️tests/🧹️react-environment/🟦️.ts")], testTimeout: 30000 },
});
