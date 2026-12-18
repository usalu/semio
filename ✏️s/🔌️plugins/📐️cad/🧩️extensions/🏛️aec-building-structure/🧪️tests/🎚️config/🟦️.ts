import { cadSpatialSessionAliasV1 } from "../../../../../../🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/📦️publication/🟦️.ts";
// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineOwnedTestConfig } from "@semio-tech/ui-react/build-tooling";

const testRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
// #endregion 🔌️Adapters

const configDir = resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");
const root = resolve(configDir, "../.."); // extension root

export default defineOwnedTestConfig({
  root: testRoot,
  resolve: { alias: cadSpatialSessionAliasV1(process.env.SEMIO_CAD_SPATIAL_SESSION) },
  test: {
    root: testRoot,
    name: "@semio-tech/cad-js-module-aec-building-structure",
    mode: "test",
    environment: "node",
    include: ["🧪️tests/🧪️semio-tech-cad-js-module-aec-building-structure/🟦️.ts"],
    coverage: { include: ["🟦️.ts"] },
  },
});
