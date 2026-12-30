import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const ticket = import.meta.dir;
const draft = resolve(ticket, process.env.BIM_REVIEW ?? "🗑️generated/sheet-draft-0830.json");
const draftPin = process.env.BIM_REVIEW_SHA256 ?? "0392cf4a9d19678eb48295d75e46052aad03a6948d5b7d5ed8acd37458fb4217";
const source = "🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts";
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

async function moduleOf(bytes: Uint8Array) {
  const js = new Bun.Transpiler({ loader: "ts" }).transformSync(new TextDecoder().decode(bytes));
  return import("data:text/javascript;base64," + Buffer.from(js).toString("base64"));
}

for (const selection of ["draft", "live"] as const) test(`${selection} armed view normalizes an empty tool before admission`, async () => {
  const review = await readFile(draft);
  expect(hash(review)).toBe(draftPin);
  const row = JSON.parse(review.toString()).changes.find((entry: { path: string }) => entry.path === source);
  expect(row.source).toBe("object");
  expect(row.after).toMatch(/^[a-f0-9]{64}$/u);
  const object = await readFile(resolve(ticket, "🗑️generated/sheet-objects", row.after));
  expect(hash(object)).toBe(row.after);
  const m = await moduleOf(selection === "draft" ? object : await readFile(resolve(source)));
  for (const [tool, expected] of [["", undefined], [null, undefined], [undefined, undefined], ["draw", "draw"]] as const) {
    const view = m.hostArmedViewContext({ locale: "en", terminology: "native", windowInstances: [{ id: "s", windowKindId: "sheet" }] }, tool, "s");
    expect(view.activeToolId).toBe(expected);
    expect(() => m.parseResolvedPluginViewState(view)).not.toThrow();
  }
});
