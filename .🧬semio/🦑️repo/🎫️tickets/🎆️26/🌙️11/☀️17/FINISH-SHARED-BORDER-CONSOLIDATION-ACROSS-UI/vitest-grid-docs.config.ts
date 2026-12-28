import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🚚️import/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/🧩️component/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📎️local-folders/🧪️tests/🧩️component/🟦️.tsx"],
    testTimeout: 30000,
  },
});
