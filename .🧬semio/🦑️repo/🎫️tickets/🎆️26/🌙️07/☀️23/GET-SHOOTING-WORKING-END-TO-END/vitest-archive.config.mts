import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

const workspace = resolve(import.meta.dirname, "../../../../../../..");
const fixtures = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";

export default defineConfig({
  root: resolve(workspace, fixtures),
  test: { include: [
    "📤️document-transfer-tabs/📦️archive-byte-references/🧪️tests/🧾️unreadable-history/🟦️.ts",
    "🗂️local-documents/🚧️library-mode/🧪️tests/🟦️.ts",
    "🧪️tests/kept-open.test.ts",
  ], maxWorkers: 1 },
});
