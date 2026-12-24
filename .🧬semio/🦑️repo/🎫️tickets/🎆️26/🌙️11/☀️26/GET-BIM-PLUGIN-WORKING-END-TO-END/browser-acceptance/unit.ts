/** 🧪️ Runs named test files of one Vitest project with one worker, under the policy the repository itself issues. No test selected is a failure. usage from the repository root: `repo tools exec --light bun -- unit.ts <project directory> <file filter>...` */
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [project, ...filters] = process.argv.slice(2);
if (!project || !filters.length) throw new Error("a project directory and at least one file filter are required");
const load = (path: string) => import(pathToFileURL(resolve(path)).href);
const { repositoryVitestPolicyV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/📋️context/🔣️policy/🟦️.ts");
const { vitestArgumentsV1 } = await load("🧰️framework/🔨️modules/🏃️process/🧪️testing/🧪️vitest/🟦️.ts");
const cwd = resolve(project), environment = { ...process.env, SEMIO_TEST_LEVEL: process.env.SEMIO_TEST_LEVEL ?? "long" };
const policy = repositoryVitestPolicyV1(cwd, environment, 1);
const args = vitestArgumentsV1(policy, [...filters, "--no-file-parallelism", "--passWithNoTests=false"], process.env.VITEST_CONFIG ?? "../../🧪️tests/🎚️config/🟦️.ts", false);
const run = spawnSync(process.env.VITEST_RUNTIME ?? "node", args, { cwd, env: { ...environment, SEMIO_VITEST_POLICY: JSON.stringify(policy) }, stdio: "inherit" });
process.exit(run.status ?? 1);
