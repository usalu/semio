"""📦 Stage exact lifetime close receipts without rebinding a retired download."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source_path = generated / "wgpu-typed-download-integrated-dec13.zip"
assert sha256(source_path.read_bytes()).hexdigest() == "72e8a5c4732d33feac14027339a0bcf7fb7ba81b6d799050111ac5fab0b3be80"
name = "typed-download-signed-renderer-close-dec13"

def once(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new, 1)

def retirement(source):
    source = once(source, "  private readonly closed = new WeakSet<TypedDownloadPort>();",
        """  private readonly closed = new WeakSet<object>();
  private readonly nativeOwners = new WeakMap<TypedDownloadPort, object>();""")
    source = once(source, "  retain(origin: TypedDownloadOrigin, port: TypedDownloadPort): void {",
        """  /** 🪢 Binds all ports of a signed actor to the exact lifetime witnessed by its native close. */
  bindNativeCloseOwner(port: TypedDownloadPort, owner: object): void {
    const current = this.nativeOwners.get(port);
    if (current !== undefined && current !== owner) throw new Error("typed-download.foreign-native-close-owner");
    this.nativeOwners.set(port, owner);
  }
  private isClosed(port: TypedDownloadPort): boolean {
    const owner = this.nativeOwners.get(port);
    return this.closed.has(port) || (owner !== undefined && this.closed.has(owner));
  }
  retain(origin: TypedDownloadOrigin, port: TypedDownloadPort): void {""")
    source = once(source, "    if (this.closed.has(port)) return;", "    if (this.isClosed(port)) return;")
    assert source.count("this.closed.has(entry.port)") == 3
    source = source.replace("this.closed.has(entry.port)", "this.isClosed(entry.port)")
    return once(source,
        """  /** 🧾 The caller supplies the exact port only after the paid native close has completed. */
  confirmNativeClose(port: TypedDownloadPort): void { this.closed.add(port); this.schedule(); }""",
        """  /** 🧾 Records verified paid close of an exact port or its captured lifetime. */
  confirmNativeClose(owner: object): void {
    this.closed.add(owner);
    if (this.timer !== undefined) { this.clock.cancel(this.timer); this.timer = undefined; }
    this.delay = 50;
    this.schedule();
  }""")

def inbox(source):
    source = once(source, 'import type { BackboneWorkerResponse } from "@semio-tech/framework/backbone";',
        '''import type { BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { typedDownloadRetirementOwner } from "../../📤️SegmentedDownload/🟦️.ts";''')
    source = once(source, 'export type CapturedSignedDownloadNotice = Readonly<{',
        '''type CloseNotice = Extract<BackboneWorkerResponse, { readonly kind: "browser-actor-typed-download-closed" }>;
type Lifetime = Pick<Notice, "clientInstanceId" | "verifiedSurfaceId" | "activationGeneration"> & { readonly instanceId: number };
type NativeOwner = { closed: boolean };
export type SignedDownloadNativeOwner = Readonly<NativeOwner>;

function lifetimeKey(runtimeKey: string, lifetime: Lifetime): string {
  return JSON.stringify([runtimeKey, lifetime.clientInstanceId, lifetime.verifiedSurfaceId, lifetime.activationGeneration, lifetime.instanceId]);
}

export type CapturedSignedDownloadNotice = Readonly<{''')
    source = once(source, "  private handler?:",
        '''  private readonly owners = new Map<string, WeakRef<NativeOwner>>();
  private readonly anchors = new WeakMap<object, { key: string; owner: NativeOwner }>();
  private readonly recentCloses = new Set<string>();
  private readonly deadOwners = new FinalizationRegistry<{ key: string; reference: WeakRef<NativeOwner> }>(
    ({ key, reference }) => { if (this.owners.get(key) === reference) this.owners.delete(key); },
  );
  private handler?:''')
    source = once(source, "  offer(runtimeKey: string, message: Notice): void {",
        '''  captureNativeOwner(runtimeKey: string, lifetime: Lifetime, mailbox: object): SignedDownloadNativeOwner {
    const key = lifetimeKey(runtimeKey, lifetime);
    const captured = this.anchors.get(mailbox);
    if (captured) {
      if (captured.key !== key) throw new Error("signed-download-notice.foreign-mailbox");
      return captured.owner;
    }
    let owner = this.owners.get(key)?.deref();
    if (!owner) {
      owner = { closed: this.recentCloses.has(key) };
      const reference = new WeakRef(owner);
      this.owners.set(key, reference);
      this.deadOwners.register(owner, { key, reference });
    }
    this.anchors.set(mailbox, { key, owner });
    return owner;
  }

  confirmNativeClose(runtimeKey: string, message: CloseNotice): void {
    const key = lifetimeKey(runtimeKey, message);
    const owner = this.owners.get(key)?.deref();
    if (owner && !owner.closed) {
      owner.closed = true;
      typedDownloadRetirementOwner.confirmNativeClose(owner);
    }
    if (!this.recentCloses.has(key) && this.recentCloses.size >= 128) this.recentCloses.delete(this.recentCloses.values().next().value!);
    this.recentCloses.add(key);
    for (const [pendingKey, notice] of this.pending) {
      if (lifetimeKey(notice.runtimeKey, notice.message) === key) this.pending.delete(pendingKey);
    }
  }

  offer(runtimeKey: string, message: Notice): void {
    const lifetime = lifetimeKey(runtimeKey, message);
    if (this.recentCloses.has(lifetime) || this.owners.get(lifetime)?.deref()?.closed) return;''')
    return once(source,
        "JSON.stringify([runtimeKey, message.clientInstanceId, message.activationGeneration, receiver, operation, generation, sequence, attempt])",
        "JSON.stringify([lifetime, receiver, operation, generation, sequence, attempt])")

def worker(source):
    return once(source, '      if (message.kind === "browser-actor-typed-download") {',
        '''      if (message.kind === "browser-actor-typed-download-closed") {
        const runtimeKey = documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", ...message.scope });
        signedDownloadNotices.confirmNativeClose(runtimeKey, message);
        return;
      }
      if (message.kind === "browser-actor-typed-download") {''')

def renderer(source):
    source = once(source,
        '''import type { TypedDownloadOrigin, TypedDownloadPort } from "../../../📤️SegmentedDownload/🟦️.ts";''',
        '''import { typedDownloadRetirementOwner, type TypedDownloadOrigin, type TypedDownloadPort } from "../../../📤️SegmentedDownload/🟦️.ts";
import type { SignedDownloadNativeOwner } from "../../🧵️backbone-worker/📥️typed-download-notices.ts";''')
    source = once(source, "  mailbox: object,\n): readonly Effect[] {",
        "  mailbox: object,\n  owner: SignedDownloadNativeOwner,\n): readonly Effect[] {")
    source = once(source,
        '    if (typeof effect !== "object" || !("downloadTypedOperation" in effect)) return [effect];',
        '    if (typeof effect !== "object" || !("downloadTypedOperation" in effect)) return [effect];\n    if (owner.closed) return [];')
    source = once(source, '''      async read(token) {
        const { result } = await request("read", exact(token));''',
        '''      async read(token) {
        const wireOrigin = exact(token);
        if (owner.closed) throw new Error("typed-download.signed-owner-closed");
        const { result } = await request("read", wireOrigin);
        if (owner.closed) throw new Error("typed-download.signed-owner-closed");''')
    source = once(source, '''      async retire(token) {
        const { result } = await request("retire", exact(token));''',
        '''      async retire(token) {
        const wireOrigin = exact(token);
        if (owner.closed) return "unknown";
        const { result } = await request("retire", wireOrigin);''')
    source = once(source, "    return [{ downloadTypedOperation: { ...metadata, origin, port } }];",
        "    typedDownloadRetirementOwner.bindNativeCloseOwner(port, owner);\n    return [{ downloadTypedOperation: { ...metadata, origin, port } }];")
    source = once(source, '''    const { instanceId } = identity;
    return attachSignedTypedDownloadPorts''',
        '''    const { instanceId } = identity;
    const owner = core.signedDownloadNotices.captureNativeOwner(actor.runtimeKey, {
      clientInstanceId: retained.clientInstanceId, verifiedSurfaceId, activationGeneration, instanceId,
    }, mailbox);
    return attachSignedTypedDownloadPorts''')
    return once(source, "    }, mailbox);\n  }, []);", "    }, mailbox, owner);\n  }, [core.signedDownloadNotices]);")

transforms = {
    "/📤️SegmentedDownload/🟦️.ts": retirement,
    "/🧵️backbone-worker/📥️typed-download-notices.ts": inbox,
    "/🏛️ShellHost/🧵️backbone-worker/🟦️.ts": worker,
    "/🟢️request-service-operation/🟦️.ts": renderer,
}
if __name__ == "__main__":
    guards = {}
    patch = []
    with ZipFile(source_path) as source:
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
