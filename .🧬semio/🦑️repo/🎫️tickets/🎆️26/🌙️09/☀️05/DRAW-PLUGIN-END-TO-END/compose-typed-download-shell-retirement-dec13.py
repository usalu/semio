"""📦 Deliver captured typed downloads through ShellHost and retire dropped effects."""
import difflib
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-shell-retirement-dec13"
parent = "wgpu-typed-download-ack-preflight-dec13"
parent_hash = "7c7e0fd3de0e129ef1b3f203d6fe8d8247892a74ee0bc89a4189d078ea8c9f11"
source_path = generated / (parent + ".zip")
capture_path = generated / (parent + "-shellkernel-dependencies-peer.zip")
assert sha256(source_path.read_bytes()).hexdigest() == parent_hash
kernel = "🧰️framework/🔨️modules/🎠️kernel/⚡️effect/🟦️.ts"
renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
stream = renderer + "📤️SegmentedDownload/🟦️.ts"
wire = renderer + "🔌️PluginRuntime/🪟️retained-ui-patch/🟦️.ts"
shell = renderer + "🏛️ShellHost/⚡️host-effects/🟦️.ts"
exports = renderer + "🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts"

def once(source, previous, replacement):
    assert source.count(previous) == 1, previous
    return source.replace(previous, replacement, 1)

with ZipFile(source_path) as source, ZipFile(capture_path) as captured:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(captured.read("manifest.json"))
    assert not guard["guardFailures"]
    changes = {}
    patches = []
    def edit(path, transform):
        peer = guard["effective"][path]["sha256"]
        if path in manifest["bases"]:
            assert manifest["bases"][path] == peer
            original = source.read("tree/" + path)
            assert sha256(original).hexdigest() == manifest["outputs"][path]
        else:
            original = captured.read("peer/" + peer)
            assert sha256(original).hexdigest() == peer
        updated = transform(original.decode())
        assert updated != original.decode(), path
        changes[path] = updated.encode()
        manifest["bases"][path] = peer
        manifest["outputs"][path] = sha256(changes[path]).hexdigest()
        patches.extend(difflib.unified_diff(original.decode().splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path))

    def effect(text):
        text = once(text, "export type Effect =", """/** 🪪 The complete retained token carried inside the host adapter. */
export type TypedDownloadOrigin = Readonly<{ receiver: number; operation: bigint; generation: bigint; sequence: number; attempt: number }>;
export type TypedDownloadRead = { readonly tag: "chunk"; readonly val: Uint8Array } | { readonly tag: "complete" | "pending" | "unknown" };
export type TypedDownloadRetirement = "accepted" | "pending" | "unknown";
export type TypedDownloadPort = Readonly<{
  read: (origin: TypedDownloadOrigin) => Promise<TypedDownloadRead>;
  retire: (origin: TypedDownloadOrigin) => Promise<TypedDownloadRetirement>;
  drive: () => Promise<void>;
}>;
type CapturedTypedDownload = Readonly<{
  filename: string;
  mimeType: string;
  encoding: "identity" | "base64";
  origin: TypedDownloadOrigin;
  port: TypedDownloadPort;
}>;

export type Effect =""")
        marker = '  | { readonly downloadMediaExport:'
        return once(text, marker, '  /** 📥 The local typed-result adapter attaches the captured host port before acknowledgement. */\n  | { readonly downloadTypedOperation: CapturedTypedDownload }\n' + marker)
    edit(kernel, effect)

    def transfer(text):
        start = text.index("export type TypedDownloadOrigin = ")
        end = text.index("export type TypedDownloadReceipt", start)
        text = text[:start] + """type CapturedTypedDownload = Extract<Effect, Readonly<Record<"downloadTypedOperation", unknown>>>["downloadTypedOperation"];
export type TypedDownloadOrigin = CapturedTypedDownload["origin"];
export type TypedDownloadPort = CapturedTypedDownload["port"];
export type TypedDownloadRead = Awaited<ReturnType<TypedDownloadPort["read"]>>;
export type TypedDownloadRetirement = Awaited<ReturnType<TypedDownloadPort["retire"]>>;

""" + text[end:]
        text = 'import type { Effect } from "@semio-tech/framework";\n' + text
        text = once(text, "/** 🌊 Streams the exact typed result", "/** 🧹 Shares retained transfers with the actor lifecycle beyond a shell render. */\nexport const typedDownloadRetirementOwner = new TypedDownloadRetirementOwner();\n\n/** 🌊 Streams the exact typed result")
        text = once(text, "readonly pendingLimit?: number }", "readonly pendingLimit?: number; readonly assertCurrent?: () => void }")
        text = once(text, "const initial = segmentedAbortReason(options.signal);", "options.assertCurrent?.();\n    const initial = segmentedAbortReason(options.signal);")
        text = once(text, "      const before = segmentedAbortReason(options.signal);", "      options.assertCurrent?.();\n      const before = segmentedAbortReason(options.signal);")
        text = once(text, '      const after = segmentedAbortReason(options.signal);', '      options.assertCurrent?.();\n      const after = segmentedAbortReason(options.signal);')
        return once(text, "    if (encoding === \"base64\" && tail.length > 0) await sink.write(decodeBase64Block(tail, true));\n    await sink.close();", "    options.assertCurrent?.();\n    if (encoding === \"base64\" && tail.length > 0) await sink.write(decodeBase64Block(tail, true));\n    options.assertCurrent?.();\n    await sink.close();")
    edit(stream, transfer)

    def friendly(text):
        marker = "function wireEffectPayloadToFriendly(effect: WireVariant): Effect | null {"
        text = once(text, marker, """type FriendlyTypedDownload = Extract<Effect, Readonly<Record<"downloadTypedOperation", unknown>>>["downloadTypedOperation"];

function capturedTypedDownload(value: Record<string, unknown>): value is FriendlyTypedDownload {
  const { filename, mimeType, encoding, origin, port } = value;
  if (typeof filename !== "string" || typeof mimeType !== "string" || (encoding !== "identity" && encoding !== "base64")
    || origin === null || typeof origin !== "object" || port === null || typeof port !== "object") return false;
  const token = origin as Record<string, unknown>;
  const downloadPort = port as Record<string, unknown>;
  const u32 = (part: unknown): part is number => typeof part === "number" && Number.isInteger(part) && part >= 0 && part <= 0xffffffff;
  const u64 = (part: unknown): part is bigint => typeof part === "bigint" && part >= 0n && part <= 0xffffffffffffffffn;
  return u32(token.receiver) && u64(token.operation) && u64(token.generation) && u32(token.sequence) && u32(token.attempt) && token.attempt <= 0xff
    && typeof downloadPort.read === "function" && typeof downloadPort.retire === "function" && typeof downloadPort.drive === "function";
}

""" + marker)
        return once(text, '    case "download-typed-operation":\n      throw new Error("typed-download-host-route-unavailable");', '    case "download-typed-operation":\n      if (!capturedTypedDownload(val)) throw new Error("typed-download-host-port-invalid");\n      return { downloadTypedOperation: val };')
    edit(wire, friendly)

    def export_effect(text):
        text = once(text, "drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_MARKER_PREFIX", "drainSegmentedMediaExport, drainTypedDownload, SEGMENTED_DOWNLOAD_MARKER_PREFIX, typedDownloadRetirementOwner")
        return once(text, "/** 💾️ Delivers an inline or segmented media export as a download. */", """/** 📥 Streams a typed export through the port captured by its original result. */
export async function applyDownloadTypedOperationEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner, effect, effectOwner }: Pick<ShellCoreAfterSpawnedSession, "segmentedDownloadAbortRef" | "isCurrentEffectOwner"> & {
  readonly effect: Extract<Effect, Readonly<Record<"downloadTypedOperation", unknown>>>;
  readonly effectOwner: ShellEffectOwnerForward;
}) {
  const { filename, mimeType, encoding, origin, port } = effect.downloadTypedOperation;
  await drainTypedDownload(filename, mimeType, encoding, origin, port, typedDownloadRetirementOwner, {
    signal: segmentedDownloadAbortRef.current.signal,
    sinkFactory: shellSegmentedDownloadSinkFactory,
    assertCurrent: () => {
      if (!isCurrentEffectOwner(effectOwner)) throw new Error("typed-download-owner-retired");
    },
  });
}

/** 🧺 Hands unpresented typed effects back to their original ports. */
export async function retireDroppedTypedDownloads(effects: readonly Effect[], start = 0): Promise<void> {
  let retained = false;
  for (let index = start; index < effects.length; index += 1) {
    const effect = effects[index];
    if (typeof effect !== "object" || !("downloadTypedOperation" in effect)) continue;
    const { origin, port } = effect.downloadTypedOperation;
    typedDownloadRetirementOwner.retain(origin, port);
    retained = true;
  }
  if (retained) await typedDownloadRetirementOwner.retry();
}

/** 💾️ Delivers an inline or segmented media export as a download. */""")
    edit(exports, export_effect)

    def host(text):
        text = once(text, "applyDownloadMediaExportEffect, applyIconRenderExportEffect, applyVideoRenderExportEffect", "applyDownloadMediaExportEffect, applyDownloadTypedOperationEffect, applyIconRenderExportEffect, applyVideoRenderExportEffect, retireDroppedTypedDownloads")
        text = once(text, '      if (dropForSealedInstance(effectOwner.plugin, baseSession, "host effects", `${effects.length} effect(s)`)) return;', '      if (dropForSealedInstance(effectOwner.plugin, baseSession, "host effects", `${effects.length} effect(s)`)) {\n        await retireDroppedTypedDownloads(effects);\n        return;\n      }')
        text = once(text, '      for (const effect of effects) {\n        if (!isCurrentEffectOwner(effectOwner)) {', '      for (const [index, effect] of effects.entries()) {\n        if (!isCurrentEffectOwner(effectOwner)) { await retireDroppedTypedDownloads(effects, index);')
        text = once(text, "      for (const [index, effect] of effects.entries()) {", "      let nextEffect = 0;\n      try {\n      for (const [index, effect] of effects.entries()) {\n        nextEffect = index + 1;")
        text = once(text, "      const nextSession = { ...baseSession, viewState: nextViewState };", "      } catch (error) {\n        await retireDroppedTypedDownloads(effects, nextEffect);\n        throw error;\n      }\n      const nextSession = { ...baseSession, viewState: nextViewState };")
        return once(text, '        if ("downloadMediaExport" in effect) {', '''        if ("downloadTypedOperation" in effect) {
          await applyDownloadTypedOperationEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner, effect, effectOwner });
          continue;
        }
        if ("downloadMediaExport" in effect) {''')
    edit(shell, host)

    manifest.update(id=name, parent={"name": source_path.name, "sha256": parent_hash})
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(manifest["outputs"].items()):
            payload = changes[part] if part in changes else source.read("tree/" + part)
            assert sha256(payload).hexdigest() == checksum, part
            archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)
with (ticket / "typed-download-shell-retirement-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
    patch.writelines(patches)
print(sha256(result.read_bytes()).hexdigest(), len(manifest["outputs"]))
