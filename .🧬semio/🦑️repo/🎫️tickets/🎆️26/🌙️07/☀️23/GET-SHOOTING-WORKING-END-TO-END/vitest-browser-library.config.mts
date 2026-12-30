import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

const workspace = resolve(import.meta.dirname, "../../../../../../..");
const library = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary";

export default defineConfig({
  root: resolve(workspace, library),
  test: { include: [
    "🧪️tests/🧩️component/🟦️.tsx",
    "🧪️tests/🧩️component/🛟️stored-file/🟦️.tsx",
    "📥️imported/🧪️tests/🟦️.ts",
    "🧳️previous/🧪️tests/🟦️.ts",
    "🧳️previous/🧪️tests/🛟️review/🟦️.ts",
    "💾️save-state/🧪️tests/⚖️truth/🟦️.ts",
    "💾️save-state/🧪️tests/🚪️leave/🟦️.ts",
  ], environment: "jsdom", maxWorkers: 1 },
});
