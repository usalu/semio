import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: [
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏱️command-stall/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️browser-keyboard-scope/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️keyboard-claim/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️os-command-shortcuts/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️paint-keyboard/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📂️picked-file-opening/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️artifact-creation-ready-opening/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️document-opening/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️opening/🟦️.ts",

      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/♿️wgpu-accessibility-interaction/🟦️.tsx",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛠️tool-shortcuts/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧰️utility-shortcuts/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🖱️shell-restart/🟦️.tsx",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️window-invocation/🧪️tests/🔬️unit/🟦️.tsx",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-layout-projection/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/🟦️.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️program-of-window/🧪️tests/🟦️.test.ts",
      "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🧪️tests/🪟️activation/🟦️.tsx"
],
    testTimeout: 30000,
  },
});
