"""📦 Integrate signed notifications and the exact local Shell download port."""
import difflib
from hashlib import sha256
import json
from pathlib import Path
import runpy
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-signed-renderer-dec13"
parent = "wgpu-typed-download-mounted-candidate-dec13"
parent_hash = "7a821ce066ca720cc68c1486d72641325805501aee39174429edbc36d61ac410"
source_path = generated / (parent + ".zip")
capture = generated / (parent + "-lanenine-dependencies-peer.zip")
helpers = runpy.run_path(str(ticket / "typed-download-apply-guarded-hunks-dec13.py"))
renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
store = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/"
shell = renderer + "🏛️ShellHost/⚡️host-effects/🟦️.ts"
attach = renderer + "🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts"
action = store + "🎯️action-dispatch/🟦️.ts"
turn = store + "📤️turn-effects/🟦️.ts"
state = store + "🗃️state/🟦️.ts"
custody = store + "🗃️state/📦️typed-download.ts"
publication = "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts"

def digest(data):
    return sha256(data).hexdigest()

def once(source, previous, replacement):
    assert source.count(previous) == 1, previous
    return source.replace(previous, replacement, 1)

def add_port(source):
    source = once(source, 'import type { BrowserActorActionResultV1 }', 'import type { BrowserActorActionResultV1, TypedDownloadOriginWire, TypedDownloadReplyWire }')
    marker = 'import type { ShellCoreAfterContributionsAndRefresh }'
    source = once(source, marker,
        'import type { TypedDownloadOrigin, TypedDownloadPort } from "../../../📤️SegmentedDownload/🟦️.ts";\n'
        'import { retireDroppedTypedDownloads } from "../../⚡️host-effects/📤️export-effects/🟦️.ts";\n' + marker)
    marker = '/** 🔵 Builds requestServiceOperation'
    source = once(source, marker, (ticket / "typed-download-signed-renderer-port-dec13.ts").read_text() + "\n" + marker)
    source = once(source, """    const { entry, current } = actor;
    if (!current() || !core.isCurrentEffectOwner(effectOwner)) throw new Error("action-owner-mismatch: signed document owner retired");
    const effects = decodeBrowserActorHostEffectsV1(result.hostEffects);""",
        """    const { entry, current, retained, identity } = actor;
    const store = retained.windows.get(identity.windowKindId);
    const effects = attachSignedTypedDownloadPorts(decodeBrowserActorHostEffectsV1(result.hostEffects), (action, origin) => {
      if (!store) return Promise.reject(new Error("typed-download.signed-surface-unavailable"));
      return retained.actions.typedDownload({
        scope: retained.scope,
        verifiedSurfaceId: retained.verifiedSurfaceId,
        activationGeneration: retained.activationGeneration,
        appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
        instanceId: identity.instanceId,
        surfaceRevision: store.getRevisionSnapshot(),
      }, action, origin);
    });
    let handedOff = false;
    try {
      if (!current() || !core.isCurrentEffectOwner(effectOwner)) throw new Error("action-owner-mismatch: signed document owner retired");""")
    start = source.index("    for (const patch of result.historyPatches)")
    end = source.index("  }, [applyHistoryPatch, core.isCurrentEffectOwner]);", start)
    body = source[start:end]
    body = once(body, '    if (effects.length > 0 || dirty.kind !== "none") await core.applyHostEffectsRef.current(effects, live, dirty, effectOwner);',
        """    if (effects.length > 0 || dirty.kind !== "none") {
      handedOff = true;
      await core.applyHostEffectsRef.current(effects, live, dirty, effectOwner);
    }""")
    return source[:start] + "".join("  " + line for line in body.splitlines(keepends=True)) + """    } finally {
      if (!handedOff) await retireDroppedTypedDownloads(effects);
    }
""" + source[end:]

def reconcile_selected_file(source):
    source = once(source, 'import { useCallback, useRef } from "../../⚛️react-port/🟦️.ts";',
        """import { useCallback, useState } from "../../⚛️react-port/🟦️.ts";
import { SelectedFileOperationsV1 } from "./🎟️selected-file-operations/🧾️registry.ts";
import type { SelectedFileRegistryV1 } from "./🎟️selected-file-operations/🟦️.ts";
import type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";""")
    source = once(source, """import { SelectedFileRegistryV1 } from "./🎟️selected-file-operations/🟦️.ts";
import type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
""", "")
    source = once(source, "export function useApplyHostEffects(core: ShellCoreAfterSpawnedSession) {",
        """export function useApplyHostEffects(core: ShellCoreAfterSpawnedSession) {
  const [selectedFileOperations] = useState<SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>>(() => new SelectedFileOperationsV1());""")
    source = once(source, '  const selectedFileOperations = useRef(new SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>()).current;\n', "")
    previous, = [line for line in source.splitlines(keepends=True) if "  useOperationCompletionSubscriptions({" in line]
    return once(source, previous, once(previous, "applyHostEffects });", "applyHostEffects, selectedFileOperations });"))

specs = [
    ("typed-download-retry-owner-dec13", None),
    ("typed-download-signed-funded-wake-dec13", {
        action: ("035fa6a5b469a543b384ba0241dda0401adfabd45825a37a183e422b4762d956", "9f1eff0e4b2c66c110c48c0e0ec50dd05483440e1647e639b3dc3cb6549caee1"),
    }),
    ("typed-download-signed-preack-capture-dec13", {
        state: ("8408a109ddad0fa4cddb288e86af142a24010e66b6447f7aa2e3194478ca7b14", "f6e972d083213a90515040cc20decd41ba6bf70c4b98d03d8c2602b3fc7d8400"),
        turn: ("c38bc5fcb2940180f4fdca42a30bf4376645542c7f9df7977adbb65985e3e327", "23c1b43ca8605fba18a240500174d84cc169f3177fafd18f6d98b53d72a8e111"),
        custody: (None, "7957eb2f606bb20a44ae5698be4e5d6283d60b126ca75cef9023ac6ff081a9b7"),
    }),
    ("typed-download-signed-observe-dec13", {
        action: ("9f1eff0e4b2c66c110c48c0e0ec50dd05483440e1647e639b3dc3cb6549caee1", "164615c4f7b2d68afa2e8e00feacf694c2d6c2f9722b48e4c2e8775f28bf0d39"),
    }),
    ("typed-download-signed-publication-dec13", {
        publication: ("2b5cd228ae80f66385b004a814448d99421de819b630abe11030a40d6bf2018c", "566fb91bd7ca2447457e07488ec654f65b4bd838d9200b053d10200be859cc6a"),
    }),
]

assert digest(source_path.read_bytes()) == parent_hash
with ZipFile(source_path) as source, ZipFile(capture) as peer:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    content = {path: source.read("tree/" + path) for path in manifest["outputs"]}
    for path, data in content.items():
        assert digest(data) == manifest["outputs"][path]
    patches = []
    def put(path, payload):
        row = guard["effective"].get(path, {})
        basis = row.get("sha256") if row.get("operation") == "put" else None
        if path in manifest["bases"]:
            assert manifest["bases"][path] == basis
        manifest["bases"][path] = basis
        manifest["outputs"][path] = digest(payload)
        content[path] = payload

    def source_for(path):
        if path in content:
            return content[path]
        assert path in guard["supplemental"]
        row = guard["effective"].get(path, {})
        if row.get("operation") != "put":
            return None
        checksum = row["sha256"]
        return peer.read("peer/" + checksum)

    for patch, specs_by_path in specs:
        patch_path = ticket / (patch + ".guarded.patch")
        patch_bytes = patch_path.read_bytes()
        changes = helpers["read_patch"](patch_bytes.decode())
        guards = specs_by_path
        if guards is None:
            guards = {path: (sha, None) for path, sha in json.loads((ticket / (patch + ".guards.json")).read_text()).items()}
        assert changes.keys() == guards.keys(), patch
        for path, hunks in changes.items():
            previous = source_for(path)
            desired_input, desired_output = guards[path]
            assert (None if previous is None else digest(previous)) == desired_input, (patch, path)
            updated = helpers["apply_hunks"](previous or b"", hunks)
            assert desired_output is None or digest(updated) == desired_output, (patch, path, digest(updated))
            put(path, updated)
        patches.append({"name": patch_path.name, "sha256": digest(patch_bytes)})

    original = source_for(attach)
    assert original is not None
    bridge = add_port(original.decode())
    put(attach, bridge.encode())
    with (ticket / "typed-download-signed-renderer-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(original.decode().splitlines(keepends=True), bridge.splitlines(keepends=True), "a/" + attach, "b/" + attach))

    baseline = peer.read("peer/" + manifest["bases"][shell]).decode()
    local_index = list(guard["live"]).index(shell)
    local = peer.read(f"live/{local_index}")
    assert digest(local) == guard["live"][shell]
    assert reconcile_selected_file(baseline) == local.decode(), "local selected-file implementation changed"
    put(shell, reconcile_selected_file(content[shell].decode()).encode())

    manifest.update(id=name, parent={"name": source_path.name, "sha256": parent_hash}, patches=patches,
                    reconciled_local={shell: digest(local)})
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(manifest["outputs"].items()):
            payload = content[part]
            assert digest(payload) == checksum
            archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)
print(digest(result.read_bytes()), len(manifest["outputs"]))
