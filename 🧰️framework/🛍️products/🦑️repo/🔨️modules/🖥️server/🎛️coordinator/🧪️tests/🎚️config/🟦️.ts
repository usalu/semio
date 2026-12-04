// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import project from "../../📦️packages/🟦️typescript/📋️project.json" with {type:"json"};

const selection = project.metadata.semio.vitestConfigs[0]!;
const testRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");
// #endregion 🔌️Adapters

/** 🧪️ Vitest for `@semio-tech/repo-coordinator`: the owner module's per-case suites under
 * `🎛️coordinator/🧪️tests`, which assert the `repo.server.coordinator` parsers against the ajv draft-07
 * oracle and the `repo.server` `<Table>Row` exports against the native PostgreSQL DDL. */
export default {
  root: testRoot,
  test: {
    root: testRoot,
    name: "@semio-tech/repo-coordinator",
    mode: "test",
    environment: selection.environment,
    include: selection.files,
    passWithNoTests: false,
    coverage: { include: ["app/**/*.ts", "app/**/*.tsx"] },
  },
};
