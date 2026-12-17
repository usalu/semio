"""📦 Finish the guarded worker lifetime close and notification retry."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import difflib
import json

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "wgpu-typed-download-integrated-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest() == "72e8a5c4732d33feac14027339a0bcf7fb7ba81b6d799050111ac5fab0b3be80"
name = "typed-download-signed-worker-close-dec13"

def once(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new, 1)

def messages(source):
    line = '  | { readonly kind: "browser-actor-typed-download";'
    return once(source, line, '  | { readonly kind: "browser-actor-typed-download-closed"; readonly scope: DocumentScope; readonly clientInstanceId: string; readonly verifiedSurfaceId: string; readonly activationGeneration: string; readonly instanceId: 0 }\n' + line)

def wire(source):
    source = once(source, '''  if (parsed.kind === "browser-actor-typed-download") {
    if (Object.keys(parsed).sort().join(",") !== "activationGeneration,clientInstanceId,instanceId,kind,notice,scope,verifiedSurfaceId") throw new Error("backbone worker: invalid typed download fields");
    const row = parsed.scope as Record<string, unknown> | undefined;
    const documentId = row === undefined ? null : workerWireIdV1(row.documentId);''',
        '''  if (parsed.kind === "browser-actor-typed-download" || parsed.kind === "browser-actor-typed-download-closed") {
    const expected = parsed.kind === "browser-actor-typed-download"
      ? "activationGeneration,clientInstanceId,instanceId,kind,notice,scope,verifiedSurfaceId"
      : "activationGeneration,clientInstanceId,instanceId,kind,scope,verifiedSurfaceId";
    if (Object.keys(parsed).sort().join(",") !== expected) throw new Error("backbone worker: invalid typed download fields");
    const row = typeof parsed.scope === "object" && parsed.scope !== null ? parsed.scope as Record<string, unknown> : null;
    const documentId = row === null ? null : workerWireIdV1(row.documentId);''')
    return once(source, "    const effects = decodeBrowserActorHostEffectsV1([parsed.notice]);",
        '''    if (parsed.kind === "browser-actor-typed-download-closed") {
      return { kind: "browser-actor-typed-download-closed", scope, clientInstanceId, verifiedSurfaceId, activationGeneration, instanceId: 0 };
    }
    const effects = decodeBrowserActorHostEffectsV1([parsed.notice]);''')

def state(source):
    source = 'import type { BackboneWorkerResponse } from "@semio-tech/framework/backbone";\n' + source
    marker = "/** 🗃️ The single private session object"
    source = once(source, marker,
        '''type TypedDownloadCloseNotice = Extract<BackboneWorkerResponse, { readonly kind: "browser-actor-typed-download-closed" }>;
const queuedTypedDownloadCloses = new WeakSet<TypedDownloadCloseNotice>();

/** 🏁 Publishes a verified paid-close notice without retaining the retired guest in the delivery retry. */
export function publishTypedDownloadClose(notice: TypedDownloadCloseNotice, post: (notice: TypedDownloadCloseNotice) => void): void {
  if (queuedTypedDownloadCloses.has(notice)) return;
  queuedTypedDownloadCloses.add(notice);
  let delayMs = 50;
  const deliver = () => {
    try {
      post(notice);
    } catch {
      setTimeout(deliver, delayMs);
      delayMs = Math.min(delayMs * 2, 5_000);
    }
  };
  deliver();
}

''' + marker)
    source = once(source, "  readonly windowKindId: string;", "  readonly windowKindId: string;\n  readonly typedDownloadCloseNotice: TypedDownloadCloseNotice;")
    return once(source, "    this.generation = nextGeneration();",
        '''    this.generation = nextGeneration();
    this.typedDownloadCloseNotice = Object.freeze({
      kind: "browser-actor-typed-download-closed", scope: this.scope,
      clientInstanceId: artifact.openClientInstanceId, verifiedSurfaceId: fields.surface.surfaceId,
      activationGeneration: this.generation.toString(), instanceId: 0,
    });''')

def close(source):
    source = once(source, 'import type { ReservationSession } from "../🗃️state/🟦️.ts";',
        '''import { publishTypedDownloadClose, type ReservationSession } from "../🗃️state/🟦️.ts";
import { post } from "../../🧾️document-state/🟦️.ts";''')
    source = once(source, "      for (let turn = 0; turn < maximumTurns; turn += 1) {",
        '''      for (let turn = 0; ; turn += 1) {
        if (turn === maximumTurns) {
          if (this.session.typedDownloads.size === 0) return "unconfirmed";
          await new Promise<void>(resolve => setTimeout(resolve, 1_000));
          assertRetained();
          turn = 0;
        }''')
    source = once(source, '''      return "unconfirmed";
    } catch {''', '''    } catch {''')
    return once(source,
        '''      if (outcome === "retired" && !this.session.typedDownloads.retireOwner(child, lifetime)) return "unconfirmed" as const;
      this.session.abort.abort();''',
        '''      if (outcome === "retired") {
        if (!this.session.typedDownloads.retireOwner(child, lifetime)) return "unconfirmed" as const;
        publishTypedDownloadClose(this.session.typedDownloadCloseNotice, post);
      }
      this.session.abort.abort();''')

transforms = {
    "/🛰️backbone/📨️worker-messages/🟦️.ts": messages,
    "/🛰️backbone/🧱️worker-wire/🟦️.ts": wire,
    "/🧷️actor-reservation/🗃️state/🟦️.ts": state,
    "/♻️guest-retirement/🟦️.ts": close,
}

if __name__ == "__main__":
    guards = {}
    patch = []
    with ZipFile(stage) as source:
        manifest = json.loads(source.read("stage.json"))
        for suffix, transform in transforms.items():
            path, = [name for name in manifest["outputs"] if name.endswith(suffix)]
            before = source.read("tree/" + path)
            guards[path] = sha256(before).hexdigest()
            assert guards[path] == manifest["outputs"][path]
            updated = transform(before.decode())
            patch.extend(difflib.unified_diff(before.decode().splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path))
    (ticket / (name + ".guarded.patch")).write_bytes("".join(patch).encode())
    (ticket / (name + ".guards.json")).write_text(json.dumps(guards, ensure_ascii=False))
    print(sha256("".join(patch).encode()).hexdigest(), len(guards))
