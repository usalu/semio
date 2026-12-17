import { resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const { repositoryVitestPolicyV1 } = await import(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/📋️context/🔣️policy/🟦️.ts"));
const { runVitestV1 } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/🧪️testing/🧪️vitest/🟦️.ts"));
const environment = { ...process.env, SEMIO_TEST_LEVEL: "standard" };
const policy = repositoryVitestPolicyV1(process.cwd(), environment, 1);
await runVitestV1(policy, ["spawned-program-session"], "../../🧪️tests/🎚️config/🟦️.ts", { ...environment, SEMIO_VITEST_POLICY: JSON.stringify(policy) });
