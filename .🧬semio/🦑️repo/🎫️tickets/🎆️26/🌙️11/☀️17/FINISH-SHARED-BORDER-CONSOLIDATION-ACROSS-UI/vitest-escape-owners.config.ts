import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root,
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🧪️tests/🧩️component/popup-owners.test.tsx", "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🧪️tests/🧩️component/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️panel-exclusivity/🧪️tests/🧩️component/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/open.test.tsx", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔽️Select/🧪️tests/🧩️component/🟦️.tsx", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗨️Popover/🧪️tests/🧩️component/🟦️.tsx"],
    testTimeout: 45000,
  },
});