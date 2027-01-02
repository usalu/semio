/** 📤️ Prepares a source-fenced natural file without committing page delivery. */
import { decodePackValue } from "@semio-tech/framework/packs";
import { localInteractionIdentityEquals, type LocalInteractionIdentity } from "@semio-tech/framework/replication";
import { receiveMediaExportBytes, type MediaTransportPort } from "../../../../🎬️media/🚚️lifecycle/🟦️.ts";
import { mediaFileDescriptorMatchesV1, type MediaFileExportV1 } from "../../../../🎬️media/📤️file/🟦️.ts";

type Identity = Readonly<{ appInstanceId: number; parentDocumentId: string | null; baseRevision: string }>;
type Actor = MediaTransportPort & { readAppDocumentIdentity(instance: number): Promise<Identity>; readDocumentFrontier(instance: number): Promise<LocalInteractionIdentity> };
type Host = (request: string, bytes: Uint8Array | null) => Promise<string>;
type Prepared = Readonly<{ token: string; name: string; totalBytes: number; identity: Identity; frontier: LocalInteractionIdentity }>;
type Options = Readonly<{ instance: number; declaration: MediaFileExportV1; actor: Actor; host: Host; current: () => boolean; retain: (token: string) => unknown; release: (token: string) => unknown; progress?: (done: number, total: number | null) => void }>;
const tokenPattern = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/u;

/** 🔒 Drains a genuine actor producer into an exact page token and leaves it sealed. */
export async function prepareNaturalSave(options: Options): Promise<Prepared> {
  const { instance, declaration, actor, host } = options;
  const live = () => { try { return options.current(); } catch { return false; } };
  const requireLive = () => { if (!live()) throw new Error("natural-save.source-retired"); };
  requireLive();
  const identity = await actor.readAppDocumentIdentity(instance);
  requireLive();
  if (identity.appInstanceId !== instance || typeof identity.parentDocumentId !== "string" || identity.parentDocumentId.length === 0 || !/^(0|[1-9][0-9]{0,19})$/u.test(identity.baseRevision) || BigInt(identity.baseRevision) > 0xffffffffffffffffn) throw new Error("natural-save.identity");
  const frontier = await actor.readDocumentFrontier(instance);
  requireLive();
  if (frontier.appInstanceId !== instance || !/^(0|[1-9][0-9]{0,19})$/u.test(frontier.generation) || BigInt(frontier.generation) > 0xffffffffffffffffn || ![frontier.revision, frontier.documentRevision, frontier.topologyRevision].every(value => /^[0-9a-f]{64}$/u.test(value)) || BigInt(`0x${frontier.documentRevision.slice(0, 16)}`) !== BigInt(identity.baseRevision)) throw new Error("natural-save.frontier");
  const matches = async () => {
    requireLive();
    const latest = await actor.readAppDocumentIdentity(instance);
    requireLive();
    if (latest.appInstanceId !== identity.appInstanceId || latest.parentDocumentId !== identity.parentDocumentId || latest.baseRevision !== identity.baseRevision) throw new Error("natural-save.source-changed");
    const latestFrontier = await actor.readDocumentFrontier(instance);
    requireLive();
    if (!localInteractionIdentityEquals(latestFrontier, frontier)) throw new Error("natural-save.frontier-changed");
  };
  let token: string | undefined;
  let totalBytes = -1;
  let written = 0;
  try {
    const complete = await receiveMediaExportBytes({
      instanceId: instance, parentDocumentId: identity.parentDocumentId, revision: BigInt(identity.baseRevision),
      outputPort: declaration.outputPort, mediaType: declaration.mediaType, port: actor,
      cancelled: () => !live(), progress: () => options.progress?.(0, null),
      yieldTurn: () => new Promise(resolve => setTimeout(resolve, 0)),
    }, {
      begin: async (descriptor, total) => {
        if (!mediaFileDescriptorMatchesV1(decodePackValue(Uint8Array.from(descriptor)), declaration)) throw new Error("natural-save.descriptor");
        await matches();
        const answer = JSON.parse(await host(JSON.stringify({ op: "file-save-begin", filename: declaration.filename, mimeType: declaration.mediaType, totalBytes: total, mode: "download" }), null)) as { token?: unknown; name?: unknown };
        if (typeof answer.token !== "string" || !tokenPattern.test(answer.token)) throw new Error("natural-save.token");
        token = answer.token;
        options.retain(token);
        if (answer.name !== declaration.filename) throw new Error("natural-save.name");
        totalBytes = total;
        requireLive();
      },
      page: async (bytes, done, total) => {
        requireLive();
        if (token === undefined || total !== totalBytes || done !== written + bytes.byteLength) throw new Error("natural-save.extent");
        if (await host(JSON.stringify({ op: "file-save-write", token }), bytes) !== "") throw new Error("natural-save.write-reply");
        written = done;
        requireLive();
        options.progress?.(done, total);
      },
    });
    requireLive();
    if (!complete || token === undefined || totalBytes < 0 || written !== totalBytes) throw new Error("natural-save.incomplete");
    await matches();
    const sealed = JSON.parse(await host(JSON.stringify({ op: "file-save-seal", token }), null)) as { state?: unknown; bytes?: unknown };
    if (sealed.state !== "sealed" || sealed.bytes !== totalBytes) throw new Error("natural-save.seal");
    await matches();
    return { token, name: declaration.filename, totalBytes, identity, frontier };
  } catch (error) {
    if (token !== undefined) {
      try {
        if (await host(JSON.stringify({ op: "file-save-abort", token }), null) !== "") throw new Error("natural-save.abort-reply");
        options.release(token);
      } catch (retirement) { throw new AggregateError([error, retirement], "natural-save.retirement-failed"); }
    }
    throw error;
  }
}
