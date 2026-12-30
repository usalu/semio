import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: [
  "🧱️elements/🌳️Tree/🔢️window-measures/🧪️tests/🟦️.test.tsx",
  "🧱️elements/📜️Scrollable/focus.test.tsx",
  "🧱️elements/📜️Scrollable/overflow-focus.test.tsx",
  "🧱️elements/🔝️Navbar/🧪️tests/geometry.test.tsx",
  "🧱️elements/🎨️Canvas/🪟️template-drag/template-transfer.test.tsx",
  "🧱️elements/🎨️Canvas/⚓️dock/🧪️tests/navbar-band.test.tsx",
  "🧱️elements/🖼️Panel/🧪️tests/keyboard-open.test.tsx",
  "🧱️elements/🖼️Panel/⌨️keyboard-open/keyboard-open.test.tsx",
  "🧱️elements/🪟️Window/🧪️tests/pane-mutation.test.ts",
  "🧱️elements/🪟️Window/🧪️tests/pane-frame-sync.test.ts",
  "🧱️elements/🪟️Window/🧪️tests/quick-actions-resize.test.tsx"
],
    testTimeout: 45000,
  },
});
