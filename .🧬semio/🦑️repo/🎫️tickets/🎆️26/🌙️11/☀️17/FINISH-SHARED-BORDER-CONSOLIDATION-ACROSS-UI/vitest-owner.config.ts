import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/🚫️guest-refusal/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🚚️asset-transport/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/✋️space-pan/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🔬️paint-witness/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🚚️image-content/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗃️shell-store-reducer/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-layout-projection/🟦️.ts"],
    testTimeout: 30000,
  },
});
