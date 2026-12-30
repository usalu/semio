/** 🔬️ Runs the delivery fixture against the hook code cut verbatim from a shell tree: `TREE=<root> bun test ./hook.test.ts`. */
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";

const tree = process.env.TREE!, modules = `${tree}/🧰️framework/🛍️products/💻️os/🔨️modules`;
const tests = `${process.env.TESTS}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧪️tests/📬️remote-delivery`;
const hook = `${modules}/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone`;
const { CLIENT, history, run } = await import(`${tests}/🎭️host.ts`);
const fixture = (await import(`${tests}/🔣️.json`)).default;
const { decodeBackboneMessage, encodeBackboneMessage } = await import(`${tree}/🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts`);
const inbound = existsSync(`${hook}/📥️inbound/🟦️.ts`) ? await import(`${hook}/📥️inbound/🟦️.ts`) : null;
const feedModule = existsSync(`${modules}/🏪️store/👷️worker/📬️document-feed/🟦️.ts`) ? await import(`${modules}/🏪️store/👷️worker/📬️document-feed/🟦️.ts`) : null;

const { FolderArchivePersistenceV1 } = await import(`/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts`);
let writes = 0;
const source = readFileSync(`${hook}/🟦️.ts`, "utf8");
const from = source.indexOf("  const failDocumentBackbone = useCallback("), to = source.indexOf("  const bindDocumentBackbone = useCallback(");
const marker = "ports.set(entry.session.instanceId, port);\n", preparedFrom = source.indexOf(marker) + marker.length, preparedTo = source.indexOf("\n      },\n    }); } catch", preparedFrom);
if (from < 0 || to < 0 || preparedFrom < marker.length || preparedTo < 0) throw new Error("hook code not found");
const body = new Bun.Transpiler({ loader: "ts" }).transformSync(`function build(env) {
const { useCallback, openDocumentSessionsRef, closeDocumentRef, sourceIngestionRef, beginDocumentSourceWork, DOCUMENT_BACKBONE_RETENTION_LIMITS, BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES, decodeBackboneMessage, encodeBackboneMessage, encodeBackboneWorkerRequest, backboneWorkerRef, deliverDocumentInboundV1, runtimeKey, entry } = env;
${source.slice(from, to)}
return { receive: message => receiveDocumentBackbone(runtimeKey, entry, message), prepared: () => {
${source.slice(preparedFrom, preparedTo)}
} };
}`);
const build = new Function(`${body}; return build;`)();

const shell = (entry: any, taken: () => void, failed: () => void) => {
  Object.assign(entry, { clientInstanceId: CLIENT, documentId: "document", creationMount: null, rejectReady: () => {}, persistence: new FolderArchivePersistenceV1(async () => { writes += 1; }) });
  return build({
    useCallback: (callback: unknown) => callback,
    openDocumentSessionsRef: { current: new Map([["document", entry]]) },
    closeDocumentRef: { current: failed },
    sourceIngestionRef: { current: { queued: () => {}, drained: () => {}, receive: (_begin: unknown, produce: () => unknown) => produce() } },
    beginDocumentSourceWork: () => null,
    DOCUMENT_BACKBONE_RETENTION_LIMITS: { maximumMessages: fixture.limits.messages, maximumBytes: fixture.limits.bytes },
    BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES: 262_144,
    decodeBackboneMessage, encodeBackboneMessage,
    encodeBackboneWorkerRequest: (request: unknown) => request,
    backboneWorkerRef: { current: { postMessage: taken } },
    deliverDocumentInboundV1: inbound?.deliverDocumentInboundV1,
    runtimeKey: "document",
    entry,
  });
};
const feed = feedModule === null ? null : (heldBytes: number, post: (message: Uint8Array) => void, overflow: () => void) => { const made: any = new feedModule.DocumentBackboneFeedV1(fixture.limits, { post, behind: () => {}, grew: () => { if (made.heldBytes > heldBytes) { made.end(); overflow(); } } }); return made; };

describe("remote delivery through the hook code", () => {
  for (const sample of fixture.cases) test(sample.name, async () => {
    writes = 0;
    const result = await run(sample, shell, feed);
    if (sample.name === "a burst to a live port" && !result.failed) expect(writes).toBeLessThanOrEqual(2);
    const expected = history(result.log.map((event: any) => event.id));
    if (sample.heldBytes && feed === null) return;
    expect({ failed: result.failed }).toEqual({ failed: sample.fails ?? false });
    if (!sample.fails) expect({ applied: result.guest.applied.length, of: expected.length }).toEqual({ applied: expected.length, of: expected.length });
    if (!sample.fails) expect(history(result.guest.applied)).toEqual(expected);
    expect(history(result.peer.applied)).toEqual(expected);
  }, 30_000);
});
