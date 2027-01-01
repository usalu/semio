import { expect, spyOn, test } from "bun:test";
import { NaturalSourceErrorV1 } from "../../../../../🔌️PluginRuntime/📚️natural-source/🟦️.ts";
import { encodePackValue } from "@semio-tech/framework/packs";
import { invokeNaturalFileActionV1, sendNaturalFilesToActionV1 } from "../🟦️.ts";
import cases from "../🧫️fixtures/lifecycle.json";

for (const row of cases) test(row.name, async () => {
  let active = row.active;
  const abort = new AbortController();
  const events: string[] = [];
  const warn = spyOn(console, "warn").mockImplementation(() => {});
  try {
    await sendNaturalFilesToActionV1({
      spec: { accept: [".png"], mediaType: "application/octet-stream", maximumBytes: 64 },
      actionId: "import", args: new Uint8Array(), instanceId: 1,
      files: row.files.map(name => new File(["content"], name)),
      current: () => active,
      track: name => {
        events.push("track:" + name);
        return { signal: abort.signal, progress: () => {}, finish: () => { events.push("finish:" + name); } };
      },
      send: async (_instance, _declaration, _action, _file, control) => {
        await Promise.resolve();
        if ("retirementUnconfirmed" in row && row.retirementUnconfirmed) {
          abort.abort();
          throw new NaturalSourceErrorV1("unconfirmed-retirement");
        }
        if ("publicationUnavailable" in row && row.publicationUnavailable) {
          abort.abort();
          throw new NaturalSourceErrorV1("unconfirmed-publication");
        }
        if (row.retireDuringSend) active = false;
        if ("abortAfterCommit" in row && row.abortAfterCommit) abort.abort();
        control?.notice?.(encodePackValue({ code: "raster.imported" }));
        if (row.refused) throw new Error("file refused");
      },
      notify: (notice, name) => { events.push(notice + ":" + name); },
      word: told => ({ code: told.code, kind: "info", text: told.code }),
      show: word => { events.push("show:" + word.code); },
    });
    expect(events).toEqual(row.events);
  } finally { warn.mockRestore(); }
});

for (const row of cases.filter(row => "abortAfterCommit" in row || "publicationUnavailable" in row)) test(`hosted actor covers ${row.name}`, async () => {
  const { files } = row;
  const publication = "publicationUnavailable" in row ? "unavailable" : "applied";
  const abort = new AbortController();
  const phases: string[] = [];
  let published = 0;
  let extent = 0;
  const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0 };
  const app = {
    id: "draw", windowKinds: [],
    actions: [{ id: "importImage", args: [{ id: "fileAccept", default: ".png" }, { id: "fileMediaType", default: "image/png" }, { id: "fileMaximumBytes", default: 64 }] }],
  };
  const actor = {};
  const effectOwner = { session: { app }, browserActor: {
    current: () => true,
    crossNaturalSource: async (step: { seq: string; events: readonly { kind: string; payload: unknown }[]; pages: readonly { cursor: { pageIndex: number } }[] }) => {
      const event = step.events[0];
      const payload = event?.payload as { extent: number; control?: string } | undefined;
      if (payload?.extent !== undefined) extent = payload.extent;
      const phase = event?.kind === "natural-source-prepare" ? "prepare" : payload?.control ?? "page";
      phases.push(phase);
      if (phase === "complete") abort.abort();
      return {
        mutationCount: phase === "complete" ? 1 : 0, hostEffects: [], historyPatches: [],
        naturalSourceReceipt: { ingress: { tag: "natural-source-ack", val: {
          loan, owner: 0n, seq: BigInt(step.seq), kind: 241, extent, phase, result: "accepted",
          pageIndex: step.pages.at(-1)?.cursor.pageIndex,
        } } },
      };
    },
  } };
  const core = {
    directBrowserActorForSession: () => actor,
    isCurrentEffectOwner: () => true,
    publishBrowserActorResult: async () => { published++; return publication; },
  };
  const transfer = invokeNaturalFileActionV1({
    core, effectOwner, app, file: new File(["content"], files[0]!), actionId: "importImage", args: {},
    task: { signal: abort.signal, progress: () => {} },
  } as unknown as Parameters<typeof invokeNaturalFileActionV1>[0]);
  if (publication === "unavailable") await expect(transfer).rejects.toMatchObject({ reason: "unconfirmed-publication" });
  else await transfer;
  expect(phases).toEqual(["prepare", "begin", "page", "complete"]);
  expect(published).toBe(1);
});
