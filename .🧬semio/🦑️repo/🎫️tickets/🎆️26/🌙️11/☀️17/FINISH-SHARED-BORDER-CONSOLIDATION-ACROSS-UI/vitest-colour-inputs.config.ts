import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const repo = resolve(import.meta.dirname, "../../../../../../..");
const os = resolve(repo, "🧰️framework/🛍️products/💻️os");
const uiLib = resolve(repo, "🧰️framework/🔨️modules/🖱️ui");

/** 🧪️ Ticket-local config running the UI Interpreter in-source suites (registered from its entry module under `import.meta.vitest`). */
export default defineConfig({
  root: os,
  server: { fs: { strict: false } },
  test: { include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⚙️puzzle3d-settings-document/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📋️renderer-types-and-forms/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/🧪️staged-arg-controls/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️extension-lifecycle/🧪️tests/🔬️unit/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/👕️canvas-presence/🧪️tests/🔬️unit/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🗺️element-host-registry/interaction-selection.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🩺️start-watch/🟦️.tsx"], includeSource: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx"], environment: "jsdom", setupFiles: [resolve(uiLib, "🧪️tests/🧹️react-environment/🟦️.ts")], testTimeout: 30000 },
});
