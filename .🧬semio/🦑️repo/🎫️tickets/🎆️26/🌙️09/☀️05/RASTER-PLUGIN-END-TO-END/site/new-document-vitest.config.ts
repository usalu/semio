import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const shell = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const site = shell.replace("🏛️ShellHost", "🛠️ShellHelpers/🧊️static-site");
const dialog = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/💬️Dialog";
const baseline = process.env.RASTER_TEST_SEALED_DIALOG;
export default defineConfig({
  plugins: baseline ? [{
    name: "raster-test-sealed-dialog",
    enforce: "pre",
    transform(_code, id) {
      if (id.endsWith(`/${dialog}/🟦️.tsx`)) return readFileSync(baseline, "utf8");
    },
  }] : [],
  root: fileURLToPath(new URL("../../../../../../../../", import.meta.url)),
  esbuild: { jsx: "automatic" },
  test: {
    include: [
      shell + "/🆕️new-document/🧪️tests/**/🟦️.ts",
      shell + "/🛟️browser-recovery/🧪️tests/replacement.test.ts",
      site + "/🧪️tests/📚️library-supersede/🟦️.ts",
      site + "/🧪️tests/🙋️question/🟦️.tsx",
      site + "/🚧️supersede/🧪️tests/🧩️component/🟦️.tsx",
      dialog + "/🧪️tests/🧩️component/🟦️.tsx",
    ],
    environment: "jsdom",
    maxWorkers: 1,
  },
});
