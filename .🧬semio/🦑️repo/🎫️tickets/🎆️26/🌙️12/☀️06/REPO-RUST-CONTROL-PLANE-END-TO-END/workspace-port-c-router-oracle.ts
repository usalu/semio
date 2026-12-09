import { writeFileSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";
const L = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const P = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process";
const { schemaCompilerEnvironmentV1 } = await import(`${L}/🎛️commands/🧬️schema/🎚️mode/🟦️.ts`);
const { repositoryVitestPolicyV1 } = await import(`${L}/🏃️process/📋️context/🔣️policy/🟦️.ts`);
const { vitestArgumentsV1 } = await import(`${P}/🧪️testing/🧪️vitest/🟦️.ts`);
const { planTestWorkersV1, readTestWorkerPolicyV1 } = await import(`${P}/🧪️testing/👷️workers/🟦️.ts`);
const { buildBudgetMs } = await import(`${P}/⏱️budget/🟦️.ts`);
// usage: bun workspace-port-c-router-oracle.ts <router-vectors.json> <reporting-encoding-vectors.json>
const out = process.argv[2]!;
const attempt = <T>(run: () => T): { ok: T } | { error: string } => { try { return { ok: run() }; } catch (error) { return { error: String((error as Error).message) }; } };

const reports = [
  '{\n  "modules": 3,\n  "compiled": 3,\n  "draft07Failures": [\n  ],\n  "dialects": {\n    "http://json-schema.org/draft-07/schema#": 3\n  },\n  "unsupportedKeywords": {\n  }\n}\n',
  '{"b":1,"a":[1,2.0,1e3,-0,0.1,1.5e-7,123456789012345678901234567890,{"z":null,"y":true}],"s":"é\\u0001\\n\\"\\\\\\/  "}',
  '{"a":1,"b":2,"a":3}',
  '[]', '{}', '[[],[{}],{"k":[]}]', '"text"', '3', 'null', '[1, 2', '', '{"a":}',
];
const encoding = reports.map((text) => ({ text, ...attempt(() => JSON.stringify(JSON.parse(text), null, 2) + "\n") }));

const modes = [
  { environment: {}, selected: null }, { environment: { SEMIO_BUILD_MODE: "release" }, selected: null },
  { environment: { SEMIO_BUILD_MODE: "prototype", A: "1" }, selected: "release" }, { environment: { SEMIO_BUILD_MODE: "fast" }, selected: null },
  { environment: {}, selected: "debug" },
];
const mode = modes.map((row) => ({ ...row, ...attempt(() => schemaCompilerEnvironmentV1(row.environment, row.selected ?? undefined)) }));

const budgets = [{}, { SEMIO_BUILD_BUDGET_MS: "0" }, { SEMIO_BUILD_BUDGET_MS: "1500" }, { SEMIO_BUILD_BUDGET_MS: "-1" }, { SEMIO_BUILD_BUDGET_MS: "1.5" }, { SEMIO_BUILD_BUDGET_MS: "abc" }, { SEMIO_BUILD_BUDGET_MS: "9007199254740992" }, { SEMIO_BUILD_BUDGET_MS: "" }, ...["  7 ", "0x10", "0o7", "0b11", "1e3", "+5", "Infinity", "-0", "1_0", "12px", "\n9\t"].map((value) => ({ SEMIO_BUILD_BUDGET_MS: value }))];
const budget = budgets.map((environment) => ({ environment, ...attempt(() => buildBudgetMs(environment)) }));

const root = "/Users/ueli/Documents/semio";
const policies = [{}, { SEMIO_TEST_BUDGET_MS: "1234" }, { SEMIO_TEST_LEVEL: "quick" }, { SEMIO_TEST_LEVEL: "exhaustive", SEMIO_TEST_BUDGET_MS: "7" }, { SEMIO_TEST_LEVEL: "bogus" }, { SEMIO_TEST_BUDGET_MS: "x" }, ...["", " 12 ", "0x10", "1e3", "1.5", "-1", "Infinity", "12px", "9007199254740991", "9007199254740992"].map((value) => ({ SEMIO_TEST_BUDGET_MS: value }))].flatMap((environment) => [1, 4].map((workers) => ({ root, environment, workers, config: "🧰️framework/🔨️modules/🧬️schema/🧪️tests/🎚️config/🟦️.ts" })));
const vitest = policies.map((row) => ({ ...row, ...attempt(() => { const policy = repositoryVitestPolicyV1(row.root, row.environment as never, row.workers); return { policy, arguments: vitestArgumentsV1(policy, [], row.config, false) }; }) }));

const table = readTestWorkerPolicyV1();
const facts = [
  { source: "host", cores: 8, hostCores: 8, memoryMegabytes: 16000 }, { source: "host", cores: 2, hostCores: 2, memoryMegabytes: 16000 }, { source: "host", cores: 16, hostCores: 16, memoryMegabytes: 1500 },
  { source: "host", cores: 16, hostCores: 16, memoryMegabytes: 1300 }, { source: "host", cores: 1, hostCores: 1, memoryMegabytes: 100000 }, { source: "host", cores: 64, hostCores: 64, memoryMegabytes: 4000 },
];
const workers = facts.flatMap((fact) => [undefined, "1", "3", "9", "0", "x"].map((override) => ({ fact, override: override ?? null, ...attempt(() => planTestWorkersV1(table, "vitest", fact as never, { override }, {})) })));

mkdirSync(dirname(out), { recursive: true });
const text = JSON.stringify({ version: 1, mode, budget, vitest, workers }, null, 1).split("_Users_ueli_Documents_semio").join("{slug}").split(root).join("{root}");
writeFileSync(out, text + "\n");
const encodingOut = process.argv[3]!;
mkdirSync(dirname(encodingOut), { recursive: true });
writeFileSync(encodingOut, JSON.stringify({ version: 1, encoding }, null, 1) + "\n");
console.log(`encoding=${encoding.length} mode=${mode.length} budget=${budget.length} vitest=${vitest.length} workers=${workers.length}`);
