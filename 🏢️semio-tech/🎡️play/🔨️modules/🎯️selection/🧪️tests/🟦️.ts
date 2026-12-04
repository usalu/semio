/** 🎯️ The changed-file to play-scope table (corpus checked by the independent Python oracle in `🐍️.py`), and the fakes-driven activation runner. */
import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import fixture from "../🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import { selectPlayScopeV1, PLAY_SELECTION_RULES } from "../🟦️.ts";
import { activationTargetV1, parseChangedPathsV1, runActivationsV1 } from "../🔌️adapters/🟦️.ts";

describe("play selection corpus", () => {
  it("validates the rules and the corpus against the schema", () => {
    for (const [name, document] of [["Rules", PLAY_SELECTION_RULES], ["Fixture", fixture]] as const) {
      const check = new Ajv({ strict: false }).compile({ ...schema, oneOf: undefined, $ref: `#/$defs/${name}` });
      expect(check(document), JSON.stringify(check.errors)).toBe(true);
    }
  });
  it.each(fixture.cases)("$name", ({ changed, expected }) => {
    expect(selectPlayScopeV1(changed, fixture.graph, fixture.rules)).toEqual(expected);
  });
  it("selects every pane variant only as the full kind", () => {
    for (const { expected } of fixture.cases) expect(expected.kind === "full").toBe(expected.scope === null && expected.variants.length > 0);
  });
});

describe("changed paths", () => {
  it("reads a journal line by line", () => {
    expect(parseChangedPathsV1("a/b.ts\r\n\n c.ts \n", false)).toEqual(["a/b.ts", "c.ts"]);
  });
  it("reads porcelain records and drops the rename source", () => {
    expect(parseChangedPathsV1(" M a.ts\0R  new.ts\0old.ts\0?? b.ts\0", true)).toEqual(["a.ts", "new.ts", "b.ts"]);
  });
  it("names the lane activation target", () => {
    expect(activationTargetV1("cad")).toBe("@semio-tech/framework-os-dev:activate-cad-react-prototype");
  });
});

describe("activation runner", () => {
  const targets = ["a", "b", "c", "d"];
  it("runs every target with bounded parallelism", async () => {
    let running = 0, peak = 0;
    const result = await runActivationsV1(targets, async () => { peak = Math.max(peak, ++running); await Promise.resolve(); await Promise.resolve(); running--; return 0; }, 2, () => false);
    expect(result).toEqual({ started: targets, failed: null, cancelled: false });
    expect(peak).toBe(2);
  });
  it("starts nothing more after a failure", async () => {
    const result = await runActivationsV1(targets, async target => target === "a" ? 1 : 0, 1, () => false);
    expect(result).toEqual({ started: ["a"], failed: "a", cancelled: false });
  });
  it("starts nothing when cancelled", async () => {
    const result = await runActivationsV1(targets, async () => 0, 2, () => true);
    expect(result).toEqual({ started: [], failed: null, cancelled: true });
  });
});
