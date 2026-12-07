import { expect, test } from "bun:test";
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import requestSchema from "../../../🌱️birth/🧬️schema/🔣️.json" with { type: "json" };
import { rootDevPlaygroundRequestV1 } from "../../../🌱️birth/📨️playground-request/🟦️.ts";
import { NativeServeExistingRefusalV1, judgeNativeServeExistingPairV1, planNativeServeExistingV1, requireNativeServeExistingV1, type NativeServeExistingPairEvidenceV1, type NativeServeExistingFactsV1, type NativeServeExistingPairV1, type NativeServeExistingVerdictV1 } from "../🟦️.ts";

const read = (name: string) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));

test("native serve-existing plan fixtures validate and the planner reproduces them", () => {
  const cases = read("./plan.json") as { id: string; facts: NativeServeExistingFactsV1; verdict: NativeServeExistingVerdictV1 }[];
  const ajv = new Ajv({ strict: false });
  expect(ajv.validate(schema, cases)).toBe(true);
  for (const row of cases) expect({ id: row.id, verdict: planNativeServeExistingV1(row.facts) }).toEqual({ id: row.id, verdict: row.verdict });
  expect(new Set(cases.flatMap(row => row.verdict.kind === "refused" ? [row.verdict.code] : []))).toEqual(new Set(Object.keys(schema.$defs.Protocol.const.refusals)));
});

test("a refused verdict becomes one typed message naming code and subjects and a launch carries its warnings", () => {
  const refused = planNativeServeExistingV1({ policy: "refuse", catalog: "current", session: "retained", models: [{ pluginId: "bim", state: "stale" }], renderer: "published", pair: { state: "matched", subjects: [] } });
  expect(() => requireNativeServeExistingV1(refused)).toThrow(NativeServeExistingRefusalV1);
  expect(() => requireNativeServeExistingV1(refused)).toThrow("--serve-existing refused (model-stale)");
  expect(() => requireNativeServeExistingV1(refused)).toThrow("[bim]");
  expect(requireNativeServeExistingV1({ kind: "launch", warnings: ["bim"] })).toEqual(["bim"]);
});

test("admits published React and native playgrounds", () => {
  const validate = new Ajv({ strict: false }).compile(requestSchema.$defs.PlaygroundRequest);
  for (const row of read("./request.json") as { argv: string[]; serveExisting: boolean | null }[]) {
    const request = rootDevPlaygroundRequestV1(row.argv);
    expect(request ? request.serveExisting === true : null).toBe(row.serveExisting);
    if (request) expect(validate(request)).toBe(true);
  }
  expect(validate({ variant: "bim", renderer: "react", profile: "prototype", serveExisting: true })).toBe(true);
  expect(validate({ variant: "bim", renderer: "native", profile: "prototype", serveExisting: true, freshLane: true })).toBe(false);
  expect(validate({ variant: "bim", renderer: "native", profile: "prototype", serveExisting: true })).toBe(true);
});

test("pair fixtures validate and the identity judge reproduces them and the Python oracle", () => {
  const cases = read("./pair.json") as ({ id: string; pair: NativeServeExistingPairV1 } & NativeServeExistingPairEvidenceV1)[];
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(schema, "serve-existing");
  expect(ajv.validate({ $ref: "serve-existing#/$defs/PairCases" }, cases)).toBe(true);
  for (const row of cases) expect({ id: row.id, pair: judgeNativeServeExistingPairV1(row) }).toEqual({ id: row.id, pair: row.pair });
  expect(new Set(cases.map(row => row.pair.state))).toEqual(new Set(["matched", "incompatible", "unattested"]));
  const oracle = spawnSync(testPythonV1() ?? "python3", ["-I", fileURLToPath(new URL("./🐍️.py", import.meta.url))], { input: JSON.stringify({ maximumSubjects: schema.$defs.Pair.properties.subjects.maxItems, cases }), encoding: "utf8" });
  if (oracle.status !== 0) throw new Error(oracle.stderr);
  expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row => row.pair));
});
