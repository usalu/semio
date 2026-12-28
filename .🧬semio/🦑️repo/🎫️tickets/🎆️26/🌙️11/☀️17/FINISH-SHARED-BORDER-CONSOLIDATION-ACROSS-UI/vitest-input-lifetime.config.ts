import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  test: {
    globals: true,
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-program-session/📦️signed-archive/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🧪️tests/🚧️supersede/owner.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎛️gesture-bar/🧪️tests/🎛️bar/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🧪️tests/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🧪️tests/🟦️.tsx","🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🧪️tests/ownership.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🧪️tests/retained-zip-negotiation.test.ts","🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🧪️tests/🚧️supersede/dialog.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🏛️host.tsx","🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🧪️tests/barrier.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/🟦️.tsx","🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/operation-completion.test.ts"],
    testTimeout: 30000,
  },
});
