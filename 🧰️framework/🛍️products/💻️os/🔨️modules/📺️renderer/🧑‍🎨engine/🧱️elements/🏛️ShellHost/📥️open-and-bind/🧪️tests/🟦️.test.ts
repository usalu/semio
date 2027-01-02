/** 📥️ A binding Open file gesture keeps the picked file open and answers the asking program with its address. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { blake3 } from "@noble/hashes/blake3.js";
import capture from "./🔣️capture.json" with { type: "json" };
import fixture from "../../🧪️tests/🧫️fixtures/📥️open-and-bind/🔣️.json" with { type: "json" };
import { openPickedFileV1, type PickedFileFlowPortV1 } from "../../📂️picked-file-opening/🟦️.ts";
import { boundPickedFileFlowV1, linkedOpenV1, naturalBindV1, openLinkedArtifactV1 } from "../🟦️.ts";

type Row = (typeof fixture.cases)[number];

const run = async (row: Row, options: Readonly<{ locale?: string; cancelWhileKeeping?: boolean; capture?: boolean; retire?: boolean; omitSnapshot?: boolean; cancelDuringCapture?: boolean }> = {}) => {
  const seen = { documentKept: false, published: false, attachmentClosed: false, appDestroyed: false, destroyed: 0, captured: null as unknown, dispatched: null as unknown, returnedToInvoker: false, order: [] as string[], told: [] as string[], outcomes: [] as string[] };
  const cancel = new AbortController();
  const picked = row.pickedName === null ? undefined : { name: row.pickedName };
  const flow: PickedFileFlowPortV1<string, { name: string }> = {
    select: async () => picked,
    claim: () => true,
    release: () => {},
    track: () => ({ signal: cancel.signal, cancel: () => cancel.abort(), finish: () => {}, progress: () => {} }),
    route: async () => ({ kind: "routed", artifactRef: fixture.dialect, resolution: {} as never }),
    resolveOwner: async () => "epw",
    importInto: async () => 7,
    commit: () => (seen.documentKept = seen.published = true),
    destroy: async () => { seen.appDestroyed = true; seen.destroyed++; },
    report: () => {},
    notify: (outcome) => seen.outcomes.push(outcome.kind),
  };
  const bind = naturalBindV1(options.capture ? { bindAction: capture.ordinaryAction, captureAction: capture.action, extensions: capture.extension } : row.args);
  await openPickedFileV1(bind === null ? flow : boundPickedFileFlowV1(flow, bind, {
    invokingAlive: () => row.invokingSessionAlive,
    keep: async () => {
      if (options.cancelWhileKeeping) cancel.abort();
      seen.documentKept = true;
      return row.documentId === null ? null : { artifactId: row.documentId, snapshot: options.capture && !options.omitSnapshot ? { hash: capture.snapshot.blake3, size: capture.snapshot.length } : undefined, retireImportedInstance: options.retire };
    },
    show: async () => {
      if (row.tabs) seen.order.push("shown");
      return (seen.published = row.tabs);
    },
    returnToInvoker: () => { seen.returnedToInvoker = true; },
    dispatch: (action, args) => {
      seen.order.push("dispatched");
      seen.dispatched = { action, args };
    },
    capture: async (action, file, args, task) => {
      if (picked === undefined) throw new Error("capture did not select a file");
      expect(file).toBe(picked);
      expect(task.signal.aborted).toBe(false);
      seen.order.push("captured");
      seen.captured = { action, file, args };
      if (options.cancelDuringCapture) cancel.abort();
    },
    tell: (text) => seen.told.push(text),
    report: () => {},
    locale: () => options.locale ?? "en",
  }));
  return { ...seen, offeredExtensions: bind?.extensions ?? null };
};

for (const row of fixture.cases) {
  test(row.name, async () => {
    const { told, outcomes, order, captured, destroyed, ...seen } = await run(row);
    expect({ ...seen, userNotified: told.length > 0 }).toEqual(row.expected as never);
    expect(outcomes).toEqual(row.args.bindAction === undefined ? ["opened"] : []);
    if (order.length === 2) expect(order).toEqual(["dispatched", "shown"]);
  });
}

test("notices are German for a German reader and name the file", async () => {
  const row = fixture.cases.find((entry) => entry.name === "wrong-extension")!;
  expect((await run(row, { locale: "de" })).told).toEqual(["„notes.txt“ ist keine .epw-Datei."]);
});

test("a cancel while the file is kept binds nothing", async () => {
  const seen = await run(fixture.cases[0]!, { cancelWhileKeeping: true });
  expect(seen.dispatched).toBeNull();
  expect(seen.outcomes).toEqual(["cancelled"]);
  expect(seen.appDestroyed).toBe(true);
});

test("arguments missing either half are a plain open", () => {
  expect(naturalBindV1(undefined)).toBeNull();
  expect(naturalBindV1({ bindAction: "select-weather-file" })).toBeNull();
  expect(naturalBindV1({ extensions: ".epw" })).toBeNull();
  expect(naturalBindV1({ bindAction: "select-weather-file", extensions: "" })).toBeNull();
});

test("capture passes the exact picked file and verified archive pin before presenting a retained instance", async () => {
  const snapshot = Uint8Array.from({ length: capture.snapshot.length }, (_, i) => (i * capture.snapshot.multiplier) & 255);
  const reference = blake3.create();
  let start = 0;
  for (const end of capture.snapshot.chunkEnds) {
    reference.update(snapshot.subarray(start, end));
    start = end;
  }
  expect(start).toBe(snapshot.length);
  const digest = Buffer.from(reference.digest()).toString("hex");
  expect(digest).toBe(capture.snapshot.blake3);
  const row = { ...fixture.cases[0]!, pickedName: capture.fileName };
  const expected = row.expected.dispatched as { args: { value: string } };
  const seen = await run(row, { capture: true });
  expect(seen.captured).toEqual({ action: capture.action, file: { name: capture.fileName }, args: { value: expected.args.value, hash: digest, size: snapshot.length } });
  expect(seen.order).toEqual(["captured", "shown"]);
  expect(seen.dispatched).toBeNull();
  expect(seen.destroyed).toBe(0);
});

test("capture retires a library import once without showing it as a new editor", async () => {
  const seen = await run(fixture.cases[0]!, { capture: true, retire: true });
  expect(seen.order).toEqual(["captured"]);
  expect(seen.destroyed).toBe(1);
  expect(seen.published).toBe(false);
  expect(seen.dispatched).toBeNull();
});

test("cancelling during capture retires the imported instance once", async () => {
  const seen = await run(fixture.cases[0]!, { capture: true, retire: true, cancelDuringCapture: true });
  expect(seen.order).toEqual(["captured"]);
  expect(seen.outcomes).toEqual(["cancelled"]);
  expect(seen.destroyed).toBe(1);
});

test("capture requires the verified pin and the original editor", async () => {
  const row = fixture.cases[0]!;
  for (const options of [{ omitSnapshot: true }, { cancelWhileKeeping: true }]) {
    const seen = await run(row, { capture: true, retire: true, ...options });
    expect(seen.captured).toBeNull();
    expect(seen.dispatched).toBeNull();
    expect(seen.destroyed).toBe(1);
  }
  const gone = await run({ ...row, invokingSessionAlive: false }, { capture: true, retire: true });
  expect(gone.captured).toBeNull();
  expect(gone.dispatched).toBeNull();
  expect(gone.destroyed).toBe(1);
});

for (const row of fixture.openLinked) {
  test(row.name, async () => {
    const seen: string[] = [];
    const invokingBefore = !("invokingBefore" in row) || row.invokingBefore !== false;
    const invokingAfter = !("invokingAfter" in row) || row.invokingAfter !== false;
    const opened = !("opened" in row) || row.opened !== false;
    let active = invokingBefore;
    await openLinkedArtifactV1(linkedOpenV1(row.args)!, {
      hasTabs: row.tabs,
      invokingAlive: () => active,
      isKept: () => row.kept,
      openKept: async (documentId, show) => { seen.push(`kept:${documentId}:${show ? "shown" : "unseen"}`); await Promise.resolve(); active = invokingAfter; return opened; },
      openOther: async () => { seen.push("router"); await Promise.resolve(); active = invokingAfter; },
      returnToInvoker: () => seen.push("returned"),
      dispatch: (action) => seen.push(`then:${action}`),
    });
    const database = new Database(":memory:");
    try {
      const {opening, focus, followUp} = database.query("SELECT ?1 AS opening, ?1 AND ?2 AND ?3 AND ?4 AS focus, ?1 AND ?2 AND ?4 AS followUp")
        .get(Number(invokingBefore), Number(invokingAfter), Number(row.tabs), Number(opened)) as {opening: number; focus: number; followUp: number};
      expect([seen.some(event => event.startsWith("kept:") || event === "router"), seen.includes("returned"), seen.some(event => event.startsWith("then:"))])
        .toEqual([opening, focus, followUp].map(Boolean));
    } finally {database.close();}
    expect(seen).toEqual(row.expected);
  });
}

test("an opening without a follow-up stays an ordinary opening", () => {
  expect(linkedOpenV1({ documentId: "doc-new" })).toBeNull();
  expect(linkedOpenV1(undefined)).toBeNull();
});
