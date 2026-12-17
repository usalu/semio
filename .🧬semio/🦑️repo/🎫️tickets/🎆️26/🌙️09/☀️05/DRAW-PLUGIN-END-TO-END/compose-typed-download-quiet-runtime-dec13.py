"""📦 Attach quiet signed downloads to the exact mounted Shell presentation."""
from hashlib import sha256
import json
from io import BytesIO
import os
import runpy
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = sys.argv[2] if len(sys.argv) > 2 else "wgpu-typed-download-signed-quiet-runtime-dec13"
assert Path(name).name == name
parent = "wgpu-typed-download-signed-package-dec13"
parent_hash = "bdfaa32744bd678e0ff85cd4afffd7c9bdd0e3639ddd9689bf73939338d2a8c4"
source_path = generated / (parent + ".zip")
capture_path = generated / (parent + "-quiet-dependencies-peer.zip")
assert sha256(source_path.read_bytes()).hexdigest() == parent_hash
hooks, inbox = json.loads((ticket / "typed-download-signed-notice-shell-paths-dec13.json").read_text())
render = hooks.split("/🧵️backbone-worker/", 1)[0]
attach = render + "/🛫️spawned-session/🟢️request-service-operation/🟦️.ts"

def once(source, previous, replacement):
    assert source.count(previous) == 1, previous
    return source.replace(previous, replacement, 1)

def worker_hook(source):
    source = once(source, 'import { usePluginInstallState }',
        'import { SignedDownloadNoticeInbox } from "./📥️typed-download-notices.ts";\nimport { usePluginInstallState }')
    source = once(source, "  const documentServiceInventoryRef =", "  const [signedDownloadNotices] = useState(() => new SignedDownloadNoticeInbox());\n  const documentServiceInventoryRef =")
    source = once(source, '      if (message.kind === "browser-actor-action-result") {',
        """      if (message.kind === "browser-actor-typed-download") {
        const runtimeKey = documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", ...message.scope });
        const retained = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
        const entry = openDocumentSessionsRef.current.get(runtimeKey);
        if (!entry || entry.clientInstanceId !== message.clientInstanceId || message.instanceId !== 0) return;
        if (retained && (retained.clientInstanceId !== message.clientInstanceId || retained.sessionInstanceId !== entry.session.instanceId)) return;
        signedDownloadNotices.offer(runtimeKey, message);
        return;
      }
      if (message.kind === "browser-actor-action-result") {""")
    return once(source, "documentServiceInventoryRef, ensureBackboneWorker\n", "documentServiceInventoryRef, ensureBackboneWorker, signedDownloadNotices\n")

def signed_hook(source):
    source = once(source, 'import { useCallback } from "../../../⚛️react-port/🟦️.ts";',
        'import { useCallback, useEffect } from "../../../⚛️react-port/🟦️.ts";')
    source = once(source, "/** 🪪 Rebuilds the exact signed token",
        "const signedDownloadPresentations = new WeakMap<object, Set<string>>();\n\n/** 🪪 Rebuilds the exact signed token")
    source = once(source,
        """  request: (action: "read" | "retire", origin: TypedDownloadOriginWire) => Promise<TypedDownloadReplyWire>,
): readonly Effect[] {
  return effects.map(effect => {
    if (typeof effect !== "object" || !("downloadTypedOperation" in effect)) return effect;
    const { origin: wire, ...metadata } = effect.downloadTypedOperation;""",
        """  request: (action: "read" | "retire", origin: TypedDownloadOriginWire) => Promise<TypedDownloadReplyWire>,
  mailbox: object,
): readonly Effect[] {
  const presented = signedDownloadPresentations.get(mailbox) ?? new Set<string>();
  signedDownloadPresentations.set(mailbox, presented);
  return effects.flatMap<Effect>(effect => {
    if (typeof effect !== "object" || !("downloadTypedOperation" in effect)) return [effect];
    const { origin: wire, ...metadata } = effect.downloadTypedOperation;
    const key = JSON.stringify([wire.receiver, wire.operation, wire.generation, wire.sequence, wire.attempt]);
    if (presented.has(key)) return [];
    if (presented.size >= 128) presented.delete(presented.values().next().value!);
    presented.add(key);""")
    source = once(source, "    return { downloadTypedOperation: { ...metadata, origin, port } };",
        "    return [{ downloadTypedOperation: { ...metadata, origin, port } }];")
    start = source.index("    const { entry, current, retained, identity } = actor;", source.index("const publishBrowserActorResult"))
    end = source.index("    let handedOff = false;", start)
    old = source[start:end]
    closure_start = old.index("    const store =")
    closure = old[closure_start:].replace("const effects = attachSignedTypedDownloadPorts(decodeBrowserActorHostEffectsV1(result.hostEffects),", "return attachSignedTypedDownloadPorts(effects,")
    closure = once(closure, "    });\n", "    }, retained.actions);\n")
    closure = once(closure, "    const store = retained.windows.get(identity.windowKindId);", "    const surfaceRevision = retained.windows.get(identity.windowKindId)?.getRevisionSnapshot();\n    const mailbox = retained.actions;\n    const { scope, verifiedSurfaceId, activationGeneration } = retained;\n    const { instanceId } = identity;")
    closure = once(closure, '      if (!store) return Promise.reject(new Error("typed-download.signed-surface-unavailable"));', '      if (surfaceRevision === undefined) return Promise.reject(new Error("typed-download.signed-surface-unavailable"));')
    closure = once(closure, "      return retained.actions.typedDownload({", "      return mailbox.typedDownload({")
    closure = once(closure, "        scope: retained.scope,\n        verifiedSurfaceId: retained.verifiedSurfaceId,\n        activationGeneration: retained.activationGeneration,", "        scope, verifiedSurfaceId, activationGeneration,")
    closure = once(closure, "        instanceId: identity.instanceId,\n        surfaceRevision: store.getRevisionSnapshot(),", "        instanceId, surfaceRevision,")
    closure = once(closure, "    }, retained.actions);", "    }, mailbox);")
    replacement = """    const { entry, current } = actor;
    const effects = captureSignedDownloads(actor, decodeBrowserActorHostEffectsV1(result.hostEffects));
"""
    source = source[:start] + replacement + source[end:]
    marker = "  const publishBrowserActorResult"
    source = once(source, marker,
        """  const captureSignedDownloads = useCallback((actor: Actor, effects: ReturnType<typeof decodeBrowserActorHostEffectsV1>) => {
    const { retained, identity } = actor;
""" + closure + """  }, []);

  const signedPresentation = useCallback((source: ActiveSession): ActiveSession | null => {
    const primary = shellStateRef.current.pluginRuntime.session;
    if (!primary) return null;
    if (sameBrowserActorProgramV1(primary, source)) return primary;
    const binding = parsePanelState(primary.viewState)?.spawnedApps.find(candidate => candidate.pluginId === source.pluginId && candidate.appId === source.app.id && candidate.instanceId === source.instanceId);
    const workspace = binding ? core.spawnedWorkspacesRef.current.read(binding) : undefined;
    return workspace ? { ...source, viewState: spawnedProgramViewStateV1(primary.viewState, source.app, workspace.activeModeId) } : null;
  }, [core.spawnedWorkspacesRef]);

  useEffect(() => core.signedDownloadNotices.bind(notice => {
    const entry = openDocumentSessionsRef.current.get(notice.runtimeKey);
    const retained = browserActorUiByRuntimeKeyRef.current.get(notice.runtimeKey);
    if (!entry || entry.clientInstanceId !== notice.message.clientInstanceId || retiredSessionDocumentOwnersRef.current.has(entry)) return true;
    if (!retained || BigInt(retained.activationGeneration) < BigInt(notice.message.activationGeneration)) return false;
    if (retained.clientInstanceId !== notice.message.clientInstanceId || retained.activationGeneration !== notice.message.activationGeneration
      || retained.verifiedSurfaceId !== notice.message.verifiedSurfaceId || retained.sessionInstanceId !== entry.session.instanceId) return true;
    const live = signedPresentation(entry.session);
    if (!live) return false;
    let actor: Actor | null;
    try { actor = directBrowserActorForSession(entry.session); } catch { return false; }
    if (!actor || actor.retained.actions !== retained.actions) return false;
    const effectOwner = captureBrowserActorEffectOwner(actor);
    if (!core.isCurrentEffectOwner(effectOwner)) return false;
    const effects = captureSignedDownloads(actor, notice.effects);
    if (effects.length > 0) {
      void core.applyHostEffectsRef.current(effects, live, { kind: "none" }, effectOwner).catch(error => {
        if (core.isCurrentEffectOwner(effectOwner)) core.showTransientNoticeRef.current(error instanceof Error ? error.message : String(error), "warning", "typed-download.signed-delivery-failed");
      });
    }
    return true;
  }), [core.signedDownloadNotices, core.browserActorUiVersion, core.session, signedPresentation, directBrowserActorForSession, captureBrowserActorEffectOwner, captureSignedDownloads, core.isCurrentEffectOwner]);

""" + marker)
    start = source.index("      const primary = shellStateRef.current.pluginRuntime.session;", source.index(marker))
    end = source.index("      const dirty = browserActorWindowConfigDispatchUiScopeV1", start)
    source = source[:start] + """      if (!current()) return;
      const live = signedPresentation(entry.session);
      if (!live) return;
""" + source[end:]
    return once(source, "  }, [applyHistoryPatch, core.isCurrentEffectOwner]);",
        "  }, [applyHistoryPatch, captureSignedDownloads, core.isCurrentEffectOwner, signedPresentation]);")

with ZipFile(source_path) as source, ZipFile(capture_path) as captured:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(captured.read("manifest.json"))
    assert not guard["guardFailures"]
    staged = {}
    hooks_base = guard["effective"][hooks]["sha256"]
    hooks_source = captured.read("peer/" + hooks_base)
    assert sha256(hooks_source).hexdigest() == hooks_base
    assert inbox in guard["supplemental"] and guard["effective"].get(inbox, {}).get("operation") != "put"
    assert guard["live"][inbox] is None
    attach_source = source.read("tree/" + attach)
    assert sha256(attach_source).hexdigest() == manifest["outputs"][attach]
    for path, basis, updated in (
        (hooks, hooks_base, worker_hook(hooks_source.decode()).encode()),
        (inbox, None, (ticket / "typed-download-signed-notice-inbox-dec13.ts").read_bytes()),
        (attach, manifest["bases"][attach], signed_hook(attach_source.decode()).encode()),
    ):
        manifest["outputs"][path] = sha256(updated).hexdigest()
        manifest["bases"][path] = basis
        staged[path] = updated
    close_path = generated / "wgpu-typed-download-signed-close-preserved-dec13.zip"
    close_hash = "be5b0da7e13b271c850b896709aa334ab0082c0a3c6a3b56b8305cdf736ece7e"
    assert sha256(close_path.read_bytes()).hexdigest() == close_hash
    baseline = json.loads(source.read("stage.json"))
    with ZipFile(close_path) as close:
        close_manifest = json.loads(close.read("stage.json"))
        for part, checksum in close_manifest["outputs"].items():
            basis = close_manifest["bases"][part]
            if part in manifest["bases"]:
                assert manifest["bases"][part] == basis
            if checksum == baseline["outputs"].get(part):
                continue
            assert part not in staged, part
            payload = close.read("tree/" + part)
            assert sha256(payload).hexdigest() == checksum
            staged[part] = payload
            manifest["bases"][part] = basis
            manifest["outputs"][part] = checksum

    worker_path = generated / "wgpu-typed-download-signed-package-dec13-quietnotice-dependencies-peer.zip"
    worker_hash = "ce20b0e289ba54c3ad85e80540d1134170113784914625b699183dd3286ee98c"
    assert sha256(worker_path.read_bytes()).hexdigest() == worker_hash
    patch = ticket / "signed-quiet-notice-dec13.guarded.patch"
    patch_bytes = patch.read_bytes()
    patch_hash = sys.argv[1] if len(sys.argv) > 1 else "26140ea0218af07778cf9fe20265871c69935962c7a9fa556f697e53b58b8676"
    assert sha256(patch_bytes).hexdigest() == patch_hash
    patcher = runpy.run_path(str(ticket / "typed-download-apply-guarded-hunks-dec13.py"))
    changes = patcher["read_patch"](patch_bytes.decode())
    bases = json.loads((ticket / "signed-quiet-notice-dec13.guards.json").read_text())
    assert changes.keys() == bases.keys()
    with ZipFile(worker_path) as worker:
        worker_guard = json.loads(worker.read("manifest.json"))
        assert not worker_guard["guardFailures"]
        for part, hunks in changes.items():
            checksum = worker_guard["effective"][part]["sha256"]
            assert checksum == bases[part] and part not in staged
            if part in baseline["outputs"]:
                assert baseline["bases"][part] == checksum
                original = source.read("tree/" + part)
                assert sha256(original).hexdigest() == baseline["outputs"][part]
            else:
                original = worker.read("peer/" + checksum)
                assert sha256(original).hexdigest() == checksum
            payload = patcher["apply_hunks"](original, hunks)
            staged[part] = payload
            manifest["bases"][part] = checksum
            manifest["outputs"][part] = sha256(payload).hexdigest()

    manifest.update(id=name, parent={"name": source_path.name, "sha256": parent_hash},
        signed_close={"name": close_path.name, "sha256": close_hash},
        worker_quiet={"name": patch.name, "sha256": patch_hash})
    result = generated / (name + ".zip")
    buffer = BytesIO()
    with ZipFile(buffer, "w") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(manifest["outputs"].items()):
            payload = staged[part] if part in staged else source.read("tree/" + part)
            assert sha256(payload).hexdigest() == checksum
            archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)
    temp = result.with_suffix(".pending")
    with temp.open("xb") as file:
        try:
            file.write(buffer.getbuffer())
            file.flush()
            os.link(temp, result)
        finally:
            temp.unlink(missing_ok=True)
print(sha256(result.read_bytes()).hexdigest(), len(manifest["outputs"]))
