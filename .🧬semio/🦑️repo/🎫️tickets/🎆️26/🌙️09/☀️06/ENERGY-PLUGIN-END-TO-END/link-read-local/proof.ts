/** 🔬️ Red proof: a linked read of an open local EPW document fails in the browser store worker. */
import { strict as assert } from "node:assert";
import { pathToFileURL } from "node:url";

const root = pathToFileURL(process.cwd() + "/🧰️framework/🛍️products/💻️os/").href;
const at = (path: string) => import(new URL(path, root).href);
const worker = "🔨️modules/🏪️store/👷️worker/";
const { openArtifact } = await at(worker + "🚪️artifact-open/🟦️.ts");
const { artifacts, artifactState, setWorkerPostTestSink } = await at(worker + "🧾️document-state/🟦️.ts");
const { ReservationLinkedReads } = await at(worker + "🧷️actor-reservation/🔗️linked-read/🟦️.ts");
const { documentRuntimeKeyV1, decodePackValue, encodeDocumentArchiveBytes } = await at("🟦️.ts");

const dialect = { artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*" };
const archive = encodeDocumentArchiveBytes({ parent_pack: Uint8Array.of(1, 0, 255, 128), parent_spr: new Uint8Array(), members: [] });
globalThis.fetch = (async () => new Response(archive.slice())) as typeof fetch;
setWorkerPostTestSink(() => {});

/** 📬️ Asks the real ledger of a hub-space requester for the head of `documentId`. */
async function read(documentId: string): Promise<string> {
  let done!: (value: string) => void;
  const settled = new Promise<string>((resolve) => { done = resolve; });
  const session = { abort: new AbortController(), child: {}, generation: 1n, closed: false, scope: { spaceId: "space" } };
  const hub = {
    session,
    backbone: { assertDocumentOwnerCurrent: () => {} },
    lanes: {
      enqueueTurn: async (work: () => Promise<void>) => work(),
      invokePoll: async (_child: unknown, events: { val: { outcome: { tag: string; val: Uint8Array } } }[]) => {
        const { tag, val } = events[0]!.val.outcome;
        done(tag === "ok" ? "ok" : (decodePackValue(val) as { message: string }).message);
        return {};
      },
    },
    patches: { driveTurnResult: async () => {} },
    retirement: { close: () => {} },
  };
  const link = { target: { artifactId: documentId, dialect }, pin: { kind: "head" }, role: "weather" };
  new ReservationLinkedReads(hub as never).schedule({ req: 1n, link: new TextEncoder().encode(JSON.stringify(link)) });
  return settled;
}

openArtifact({ documentId: "weather", schema: "s.stdio.epw", bindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: "/local" }], actor: "actor-1", watchExternal: false } as never);
for (let turn = 0; turn < 32 && !artifactState("weather")?.folderArchive; turn++) await new Promise((resolve) => setTimeout(resolve, 0));
const local = artifactState("weather")!;
assert.ok(local.folderArchive, "the local EPW is open and holds its persisted archive");
assert.equal(local.executionTargetLease, null);
assert.equal(local.browserActorReservation, null);
console.log("space-keyed lookup finds it:", artifactState("weather", "space") !== undefined);
const result = await read("weather");
console.log("linked read:", result);
artifacts.set(documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", spaceId: "space", documentId: "weather" }), local);
console.log("linked read with the lookup forced:", await read("weather"));
artifacts.clear();
assert.equal(result, "ok", "red: an open local EPW cannot be read");
