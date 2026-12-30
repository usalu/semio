import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: process.cwd(),
  cacheDir: fileURLToPath(new URL("./🗑️generated/accessibility-test-cache", import.meta.url)),
  test: {
    environment: "jsdom",
    globals: true,
    maxWorkers: 1,
    include: [
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📤️checked-media-export/🟦️.ts",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧪️tests/shared-border-dock.test.tsx",
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/📜️page-window/🟦️.tsx",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.test.tsx",
      "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🧪️tests/resize-frame.test.tsx",
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️pinned-chrome/🧪️tests/🟦️.ts",
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/♿️editable-controls/🟦️.tsx",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/⌨️roving-tabindex.tsx",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/⌨️window-boundary.test.ts",
    ],
  },
});
