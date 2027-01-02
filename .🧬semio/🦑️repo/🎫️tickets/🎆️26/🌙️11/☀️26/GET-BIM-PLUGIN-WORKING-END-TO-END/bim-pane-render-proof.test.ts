import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import vectors from "./bim-pane-render-proof.vectors.json";

const dir = new URL("./🗑️generated/bim-pane-render-proof-stage/", import.meta.url);
const bytes = readFileSync(new URL("review.json", dir));
const sha = (data: Uint8Array) => Bun.SHA256.hash(data, "hex");
expect(sha(bytes)).toBe("fefd473b488ca2385c08f4198882b92eb1f94ec701dd75f47729ac31aa75f575");
type Row = { path: string; after: string };
const { changes } = JSON.parse(bytes.toString()) as { changes: Row[] };
function read(suffix: string) {
  const entry = changes.find(row => row.path.endsWith(suffix))!;
  const bytes = readFileSync(new URL(entry.after, dir));
  expect(sha(bytes)).toBe(entry.after);
  return bytes.toString();
}
const root = JSON.parse(readFileSync(new URL("../bim-candidate-source-1625.json", dir), "utf8")).root;
const receiptModule = pathToFileURL(root + "/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
const source = read("/pane-render-proof.ts").replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts", receiptModule);
const { readPaneRenderOutcome } = await import("data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64"));
const mount = { session: "actor", type: "mount", sequence: 3, windowId: "plan", kind: "plan", incarnation: "new" } as const;
const lifetime = { activationGeneration: 4n, instanceId: 3, guestLifetime: 7n };
const owner = {
  scope: {spaceId: "space", documentId: "bim"}, clientInstanceId: "client", verifiedSurfaceId: "surface",
  activationGeneration: "4", instanceId: 3, lifetime, mount, paneEpoch: 3n,
};
const request = { lifetime, transitionSequence: 3n, paneEpoch: 3n, refreshId: 9n, windowId: "plan", windowKindId: "plan" };
const frame = { request, surface: { instance: 3, surface: "plan" }, revision: 8n, patchReceipt: { lifetime, patchSequence: 2n } };
const terminal = (val: object, tag = "refreshed") => ({ status: { tag: "idle" }, paneRenderOutcome: { tag, val } });

test("the WIT slot uses a native lifecycle and canonical UI-patch receipt", () => {
  const contract = read("/📜️pane-render-proof.wit");
  expect(contract).toContain("patch-receipt: ui-patch-receipt");
  expect(contract).toContain("refresh-id: u64");
  expect(contract).toContain("unchanged(pane-render-receipt)");
  expect(read("/📜️reactor.wit")).toContain("pane-render-outcome: option<pane-render-outcome>");
  const value = readPaneRenderOutcome(terminal(frame), owner, 9n);
  expect(value).toEqual({ kind: "fresh", lifetime, mount, paneEpoch: 3n, surface: "plan", revision: 8, receipt: [4, 3, 7, 2] });
});

test("neutral result vectors agree with an independent SQLite model", () => {
  const db = new Database(":memory:");
  try {
    const classify = db.query(`SELECT CASE
      WHEN NOT ?3 THEN NULL
      WHEN ?1 = 'pending' AND ?2 = 'more-work' THEN 'pending'
      WHEN ?2 NOT IN ('idle','checkpoint-ready') THEN NULL
      WHEN ?1 = 'rejected' THEN 'rejected'
      WHEN NOT ?4 THEN NULL
      WHEN ?1 = 'refreshed' THEN 'fresh'
      WHEN ?1 = 'unchanged' THEN 'unchanged'
      ELSE NULL END AS kind`);
    for (const row of vectors) {
      const expectedRequest = row.target ? request : { ...request, paneEpoch: 1n, windowId: "foreign" };
      const val = row.tag === "pending" || row.tag === "rejected" ? expectedRequest : {
        ...frame, request: expectedRequest, patchReceipt: row.patch ? frame.patchReceipt : null,
      };
      const variant = { tag: row.tag, val };
      const result = readPaneRenderOutcome({ status: { tag: row.status }, paneRenderOutcome: row.wrapped ? { tag: "some", val: variant } : variant }, owner, 9n);
      expect(result?.kind ?? null, row.name).toBe(row.expected);
      expect(classify.get(row.tag, row.status, Number(row.target), Number(row.patch)), row.name).toEqual({ kind: row.expected });
    }
  } finally { db.close(); }
});

test("stale refresh, lifetime, surface, malformed bounds and added fields refuse", () => {
  const mutations = [
    { ...frame, request: { ...request, refreshId: 8n } },
    { ...frame, request: { ...request, transitionSequence: 1n } },
    { ...frame, request: { ...request, lifetime: { ...lifetime, guestLifetime: 6n } } },
    { ...frame, request: { ...request, windowKindId: "section" } },
    { ...frame, surface: { instance: 4, surface: "plan" } },
    { ...frame, surface: { instance: 3, surface: "section" } },
    { ...frame, patchReceipt: { lifetime, patchSequence: 0n } },
    { ...frame, patchReceipt: { lifetime, patchSequence: 1n << 64n } },
    { ...frame, patchReceipt: { lifetime: { ...lifetime, activationGeneration: 5n }, patchSequence: 2n } },
    { ...frame, revision: BigInt(Number.MAX_SAFE_INTEGER) + 1n },
    { ...frame, revision: 8 },
    { ...frame, extra: true },
  ];
  for (const val of mutations) expect(readPaneRenderOutcome(terminal(val), owner, 9n)).toBeNull();
  expect(readPaneRenderOutcome({ status: { tag: "idle" }, paneRenderOutcome: { tag: "none" } }, owner, 9n)).toBeNull();
  expect(readPaneRenderOutcome(terminal(frame), owner, 0n)).toBeNull();
});
