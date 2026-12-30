import { join } from "node:path";

const picture = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🖼️picture";

export default {
  cacheDir: join(import.meta.dirname, "🗑️generated", "picture-vitest"),
  esbuild: { jsx: "automatic" },
  test: { include: [`${picture}/bridge.test.tsx`] },
};
