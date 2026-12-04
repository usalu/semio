/** 🧾️ Law: acceptance resumes per case — the decision table, the fault attribution and the phase extraction match every language-neutral vector and the independent Python oracle; a fake scenario set (pass, product failure, transport failure, cancelled) shows that a resume replays only missing, stale, cancelled and transport-failed cases, a product failure only on request, and the attempt ceiling stops a transport failure; receipts and the plan are written whole to disk with their locations; Ajv admits what the in-repo validator admits; and every message exists in English and German.
 * @see ../🟦️.ts */
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import texts from "../📖️texts/🔣️.json" with { type: "json" };
import vectors from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { admitPlanV1, admitReceiptV1, attributeFaultV1, cancelledLineV1, decideCaseV1, fileReceiptStoreV1, memoryReceiptStoreV1, phaseLineV1, phaseLinesV1, planLinesV1, receiptV1, resultLinesV1, resumeCampaignV1, stepLinesV1, type CaseV1, type LookupV1, type OutcomeV1, type ReceiptStoreV1, type ReceiptV1 } from "../🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const expand = (row: Record<string, unknown>, id = "a"): ReceiptV1 => ({ version: 1, suite: "fake", case: id, completed: true, evidence: "fixture", steps: [], errors: [], phases: {}, finishedAt: "2026-12-03T10:00:00.000Z", ...row } as unknown as ReceiptV1);
const lookupOf = (row: { state: string; receipt?: Record<string, unknown> }): LookupV1 => row.state === "found" ? { state: "found", receipt: expand(row.receipt!) } : { state: row.state as "missing" | "corrupt" };

describe("decision table", () => {
  test("the Python oracle agrees with every vector", () => {
    const oracle = spawnSync("python3", ["-I", join(here, "🐍️.py")], { encoding: "utf8" });
    expect(oracle.status, oracle.stdout + oracle.stderr).toBe(0);
    expect(JSON.parse(oracle.stdout).failures).toEqual([]);
  });
  for (const row of vectors.decisions) test(row.name, () => expect(decideCaseV1(lookupOf(row.lookup as never), row.identity, row.options)).toBe(row.action as never));
});

describe("fault attribution and extraction", () => {
  for (const row of vectors.attributions) test(row.name, () => expect(attributeFaultV1(row.kind as OutcomeV1["kind"], row.tail, row.steps).attribution).toBe(row.attribution as never));
  test("phase lines are summed and scenario time excludes browser startup and preview suspension", () => {
    const { tail, seconds, waitSeconds, expected } = vectors.phases;
    const receipt = receiptV1({ suite: "fake", case: "a", sourceDigest: "a".repeat(64), publicationDigest: "b".repeat(64), attempts: 1, outcome: { kind: "passed", seconds, tail, waitSeconds }, shared: {}, finishedAt: "2026-12-03T10:00:00.000Z" });
    expect(receipt.phases).toEqual(expected);
    expect(phaseLinesV1(phaseLineV1("relayMs", 12.4))).toEqual({ relayMs: 12 });
  });
  test("step lines are the ordinal lines", () => expect(stepLinesV1(vectors.steps.tail)).toEqual(vectors.steps.expected));
});

const digestOf = (camp: (typeof vectors.campaigns)[number], index: number) => Object.fromEntries(Object.entries(camp.sources).map(([id, digest]) => {
  const changed = camp.rounds.map((round, at) => ({ at, round })).filter(row => row.at <= index && ((row.round as { sourceChange?: string[] }).sourceChange ?? []).includes(id)).at(-1);
  return [id, changed === undefined ? digest : String(changed.at) + digest.slice(1)];
}));

async function play(camp: (typeof vectors.campaigns)[number], store: ReceiptStoreV1): Promise<void> {
  for (const [index, round] of camp.rounds.entries()) {
    const sources = digestOf(camp, index), cases: CaseV1[] = camp.cases.map(row => ({ id: row.id, file: row.file, sourceDigest: sources[row.id]! })), outcomes = round.outcomes as Record<string, { kind: OutcomeV1["kind"]; tail: string }>, controller = new AbortController();
    if ((round as { abort?: boolean }).abort) controller.abort();
    const asked: string[] = [];
    const result = await resumeCampaignV1({ suite: "fake", cases, publicationDigest: round.publication, store, options: { fresh: false, retryProduct: false, ...round.options }, signal: controller.signal, now: () => new Date("2026-12-03T10:00:00.000Z"),
      execute: async (todo, record) => { for (const row of todo) { asked.push(row.id); const outcome = outcomes[row.id]; if (outcome !== undefined) record(row.id, { ...outcome, seconds: 1 }); } } });
    const label = `${camp.name} / ${index}: ${round.note}`;
    const per = (pick: (row: ReceiptV1) => unknown) => Object.fromEntries(Object.entries(result.receipts).map(([id, row]) => [id, pick(row)]));
    const same = (what: string, got: unknown, want: unknown) => expect({ label, what, got }).toEqual({ label, what, got: want });
    same("ran", result.ran, round.ran); same("asked", asked, round.ran); same("statuses", per(row => row.status), round.statuses);
    same("attributions", per(row => row.attribution), round.attributions); same("attempts", per(row => row.attempts), round.attempts); same("exit", result.exitCode, round.exitCode);
  }
}

describe("fake scenario sets resume per case", () => {
  for (const camp of vectors.campaigns) {
    test(`${camp.name} (memory store)`, async () => {
      const seed = (camp as { seed?: Record<string, string> }).seed ?? {};
      await play(camp, memoryReceiptStoreV1(Object.fromEntries(Object.keys(seed).map(id => [id, { junk: 1 }]))));
    });
    test(`${camp.name} (file store)`, async () => {
      const directory = mkdtempSync(join(tmpdir(), "receipts-")), seed = (camp as { seed?: Record<string, string> }).seed ?? {};
      try {
        for (const id of Object.keys(seed)) writeFileSync(join(directory, `${id}.receipt.json`), "{not json");
        const store = fileReceiptStoreV1(directory);
        await play(camp, store);
        const files = readdirSync(directory).sort();
        expect(files).toEqual([...camp.cases.map(row => `${row.id}.receipt.json`), "plan.json"].sort());
        const plan = admitPlanV1(JSON.parse(readFileSync(join(directory, "plan.json"), "utf8")));
        expect(plan?.cases.map(row => [row.case, row.receipt])).toEqual(camp.cases.map(row => [row.id, store.locate(row.id)]));
      } finally { rmSync(directory, { recursive: true, force: true }); }
    });
  }
  test("a receipt that names another case is unreadable", () => {
    const store = memoryReceiptStoreV1({ a: expand({ status: "passed", attribution: "none", attempts: 1, sourceDigest: "a".repeat(64), publicationDigest: "b".repeat(64) }, "b") });
    expect(store.read("a").state).toBe("corrupt");
  });
});

describe("schema", () => {
  const ajv = new Ajv2020({ strict: false }), receipt = expand({ status: "passed", attribution: "none", attempts: 1, sourceDigest: "a".repeat(64), publicationDigest: "b".repeat(64) });
  const validateReceipt = ajv.compile(schema), validatePlan = new Ajv2020({ strict: false }).compile({ ...schema, $ref: "#/definitions/Plan" });
  const plan = { version: 1, suite: "fake", directory: "/x", publicationDigest: "b".repeat(64), cases: [{ case: "a", file: "a.test.ts", sourceDigest: "a".repeat(64), receipt: "/x/a.receipt.json" }], resume: ["repo", "journeys", "s.json"] };
  test("Ajv and the in-repo validator agree on a valid receipt and plan", () => {
    expect(validateReceipt(receipt)).toBe(true); expect(admitReceiptV1(receipt)).toBeDefined();
    expect(validatePlan(plan)).toBe(true); expect(admitPlanV1(plan)).toBeDefined();
  });
  for (const [name, broken] of [["a short digest", { ...receipt, sourceDigest: "abc" }], ["an unknown status", { ...receipt, status: "flaky" }], ["a missing phase object", { ...receipt, phases: undefined }], ["an extra field", { ...receipt, extra: 1 }]] as const) test(`both refuse ${name}`, () => {
    expect(validateReceipt(broken)).toBe(false); expect(admitReceiptV1(broken)).toBeUndefined();
  });
});

describe("messages", () => {
  test("every message exists in English and German with the same placeholders", () => {
    const names = (text: string) => [...text.matchAll(/\{(\w+)\}/gu)].map(row => row[1]).sort();
    for (const [key, row] of Object.entries(texts.messages)) { expect(row.en.length, key).toBeGreaterThan(0); expect(row.de.length, key).toBeGreaterThan(0); expect(names(row.de), key).toEqual(names(row.en)); }
    for (const action of schema.definitions.Action.enum) expect(Object.keys(texts.messages), action).toContain(`action.${action}`);
  });
  test("the plan, receipts and cancellation are announced in both languages", async () => {
    const store = memoryReceiptStoreV1(), cases: CaseV1[] = [{ id: "a", file: "a.ts", sourceDigest: "a".repeat(64) }, { id: "b", file: "b.ts", sourceDigest: "b".repeat(64) }];
    const result = await resumeCampaignV1({ suite: "fake", cases, publicationDigest: "c".repeat(64), store, options: { fresh: false, retryProduct: false }, execute: async (_todo, record) => { record("a", { kind: "passed", seconds: 2, tail: "step 1/1" }); record("b", { kind: "failed", seconds: 1, tail: "ECONNRESET" }); } });
    const en = resultLinesV1("en", "fake", result, ["repo", "journeys", "s.json"]), de = resultLinesV1("de", "fake", result, ["repo", "journeys", "s.json"]);
    expect(en.at(-2)).toContain("1 passed, 0 product failures, 1 transport failures"); expect(de.at(-2)).toContain("1 bestanden, 0 Produktfehler, 1 Transportfehler");
    expect(en.at(-1)).toContain("resume with: repo journeys s.json"); expect(de.at(-1)).toContain("Wiederaufnahme mit");
    expect(planLinesV1("en", "fake", "/x", result.decisions)[0]).toContain("2 of 2 cases to run"); expect(planLinesV1("de", "fake", "/x", result.decisions)[0]).toContain("2 von 2 Fällen");
    expect(cancelledLineV1("de", "fake", 2)).toContain("2 Fälle");
  });
});
