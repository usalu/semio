import { resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const { repositoryVitestPolicyV1 } = await import(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/📋️context/🔣️policy/🟦️.ts"));
const { runVitestV1 } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/🧪️testing/🧪️vitest/🟦️.ts"));
const policy = repositoryVitestPolicyV1(import.meta.dir, process.env, 1);
await runVitestV1(policy, [], "archive-poll-vitest.config.ts", { ...process.env, SEMIO_VITEST_POLICY: JSON.stringify(policy) });
