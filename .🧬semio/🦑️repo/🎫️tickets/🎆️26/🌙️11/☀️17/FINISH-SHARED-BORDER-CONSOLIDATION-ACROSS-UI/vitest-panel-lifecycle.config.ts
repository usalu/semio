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
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/activity.test.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.test.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🧹️unload.tsx",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🏛️host.tsx",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🔁️callbacks.tsx",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗃️shell-store-reducer/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/♿️action-argument-gate/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🪝️port.test.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🌱️artifact-creation-contracts/🟦️.ts",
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
