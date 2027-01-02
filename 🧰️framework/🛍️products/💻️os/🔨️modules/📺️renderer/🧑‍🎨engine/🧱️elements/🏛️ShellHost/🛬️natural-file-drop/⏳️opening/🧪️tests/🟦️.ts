import ownership from "../🧫️fixtures/target-ownership.json";
import { droppedOpeningCodeV1, retainedDropOwnerV1 } from "../🟦️.ts";
import { expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { droppedFilesHeldV1, droppedOpeningTextV1, holdDroppedFilesV1, type DroppedDocumentSignalsV1 } from "../🟦️.ts";
import { installNaturalFileDropV1 } from "../../🟦️.ts";

it.each(fixture.cases)("$name", async ({ signals, outcome, waited }) => {
  const rows = signals as readonly DroppedDocumentSignalsV1[];
  let at = 0;
  let told = 0;
  const read = () => rows[at]!;
  expect(droppedFilesHeldV1(read())).toBe(outcome !== "now");
  await expect(holdDroppedFilesV1(read, () => told++, async () => { at = Math.min(at + 1, rows.length - 1); })).resolves.toBe(outcome);
  expect(told).toBe(waited ? 1 : 0);
});

it("says in both languages that the document is still opening", () => {
  expect(droppedOpeningTextV1("waiting", "small.asc", "en")).toContain("still opening");
  expect(droppedOpeningTextV1("waiting", "small.asc", "de")).toContain("noch geöffnet");
  expect(droppedOpeningTextV1("not-opened", "small.asc", "de")).toContain("„small.asc“");
});

it("hands a held drop over only once it is released, and not at all when it is refused", async () => {
  const listeners = new Map<string, (event: Event) => void>();
  const target = { addEventListener: (type: string, listener: (event: Event) => void) => void listeners.set(type, listener), removeEventListener: () => {} };
  const released = document.createElement("div");
  const taken: (EventTarget | null)[] = [];
  let release!: (at: EventTarget | null) => void;
  installNaturalFileDropV1(target, async () => {}, async (_files, at) => void taken.push(at), () => new Promise((resolve) => { release = resolve; }));
  const drop = () => listeners.get("drop")!(Object.assign(new Event("drop", { cancelable: true }), { dataTransfer: { types: ["Files"], files: [new File([], "small.asc")] } }));
  drop();
  expect(taken).toEqual([]);
  release(released);
  await new Promise((resolve) => setTimeout(resolve));
  expect(taken).toEqual([released]);
  drop();
  release(null);
  await new Promise((resolve) => setTimeout(resolve));
  expect(taken).toEqual([released]);
});

it.each(fixture.kept)("$name", async ({ files, placed, expected }) => {
  const listeners = new Map<string, (event: Event) => void>();
  const target = { addEventListener: (type: string, listener: (event: Event) => void) => void listeners.set(type, listener), removeEventListener: () => {} };
  const got: string[] = [];
  let deliver: (() => void) | undefined;
  installNaturalFileDropV1(target, async (file) => void got.push(`open ${file.name}`), (dropped) => (placed ? Promise.resolve(void got.push(`place ${dropped.map((file) => file.name).join(" ")}`)) : undefined), undefined, (kept) => { deliver = kept; return true; });
  listeners.get("drop")!(Object.assign(new Event("drop", { cancelable: true }), { dataTransfer: { types: ["Files"], files: files.map((name) => new File([], name)) } }));
  await new Promise((resolve) => setTimeout(resolve));
  expect(got).toEqual([]);
  deliver!();
  await new Promise((resolve) => setTimeout(resolve));
  expect(got).toEqual(expected);
});


for (const row of ownership) it(row.name, () => {
  let live = false, refusals = 0;
  const check = retainedDropOwnerV1(() => live, () => { refusals++; });
  expect(row.live.map(value => { live = value; return check(); })).toEqual(row.continues);
  expect(refusals).toBe(row.refusals);
});

it("names an unavailable target in both supported locales without naming a changed document", () => {
  expect(droppedOpeningCodeV1("target-unavailable")).toBe("shell.fileDrop.target-unavailable");
  expect(droppedOpeningTextV1("target-unavailable", "unrelated.png", "en")).toBe("The drop could not finish because its target window is unavailable.");
  expect(droppedOpeningTextV1("target-unavailable", "unrelated.png", "de")).toBe("Die Ablage konnte nicht abgeschlossen werden, weil das Zielfenster nicht verfügbar ist.");
});
