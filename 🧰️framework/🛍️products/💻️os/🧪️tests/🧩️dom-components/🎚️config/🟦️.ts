// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
import { repoTestArtifactEnvironment } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🌿️environment/🧪️test-output/🟦️.ts";
// #endregion 🔌️Adapters

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../📦️packages/🟦️typescript");
const repoRoot = resolve(root, "../../../../..");

/** 🧩️ Vitest in a DOM (jsdom) for the component tests of the OS renderer: every `🧪️tests/🧩️component` file below `🔨️modules/📺️renderer` runs here through `repo test-file`, which finds this config in the `vitestConfigs` of the project file.
 * @see ../../../📦️packages/🟦️typescript/📋️project.json */
export default defineConfig({
  root,
  test: {
    root,
    name: "@semio-tech/framework-os-dom",
    environment: "jsdom",
    env: { SEMIO_TEST_ARTIFACT_DIR: repoTestArtifactEnvironment(repoRoot, "os-dom").SEMIO_TEST_ARTIFACT_DIR! },
    include: ["../../🔨️modules/📺️renderer/**/🧪️tests/🧩️component/🟦️.ts", "../../🔨️modules/📺️renderer/**/🧪️tests/🧩️component/🟦️.tsx", "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🧪️tests/history-shortcuts.test.tsx"],
    setupFiles: [resolve(root, "../../../../🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    passWithNoTests: false,
  },
});
