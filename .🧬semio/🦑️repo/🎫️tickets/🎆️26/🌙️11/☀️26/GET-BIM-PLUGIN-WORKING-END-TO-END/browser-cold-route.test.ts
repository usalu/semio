import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("the current playground schema admits only the retained BIM React route", async () => {
  const path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json";
  const schema = await Bun.file(path).json();
  const validate = new Ajv({ strict: false }).compile(schema.$defs.PlaygroundRequest);
  const digest = "a".repeat(64);
  const retained = { variant: "bim", renderer: "react", profile: "prototype", serveExisting: true, sourceCut: true, sourceCutDigest: digest };
  const ordinary = { variant: "bim", renderer: "native", profile: "prototype", serveExisting: true };
  const cases = {
    successor: retained,
    missingDigest: { ...retained, sourceCutDigest: undefined },
    malformedDigest: { ...retained, sourceCutDigest: "wrong" },
    nativeCut: { ...retained, renderer: "native" },
    releaseCut: { ...retained, profile: "release" },
    ordinary,
    freshCut: { ...retained, freshLane: true },
    componentCut: { ...retained, sourceCutComponent: true },
  };
  using db = new Database(":memory:");
  const oracle = db.query<{ ok: number }, [string]>("select ?1 in ('successor','ordinary') as ok");
  for (const [name, value] of Object.entries(cases)) expect(validate(value), name).toBe(Boolean(oracle.get(name)?.ok));
});
