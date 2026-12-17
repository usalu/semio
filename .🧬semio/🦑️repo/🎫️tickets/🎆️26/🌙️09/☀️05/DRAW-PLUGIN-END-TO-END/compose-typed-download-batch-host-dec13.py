"""📦 Bound typed-download batches end to end on the host while retaining page backpressure."""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from hashlib import sha256
from io import BytesIO
import json
import os

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-batch-host-dec13"
base = "wgpu-typed-download-confirmed-close-dec13"
source_path = generated / (base + ".zip")
base_hash = "32c7566a20c62df040e7ccc6ea3ed41a38b03bd77ee8100b1555fabde1f1747c"
capture_path = generated / (base + "-batchhost-dependencies-peer.zip")
assert sha256(source_path.read_bytes()).hexdigest() == base_hash

leaf, policy, fixture, actor_package, framework_package, framework_leaf = json.loads((ticket / "typed-download-batch-host-paths-dec13.json").read_text())

def once(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new, 1)

def contract(source):
    source = once(source, "  chunkBytes: 4096,", "  chunkBytes: 4096,\n  maximumBatchChunks: 16,")
    marker = "/** 🔢 Admits the runtime's canonical"
    return once(source, marker,
        '''/** 📦 Validates the bounded pages of one paid typed download read. */
export function admitTypedDownloadBatch(value: unknown): readonly Uint8Array[] {
  if (!Array.isArray(value) || value.length === 0 || value.length > SEGMENTED_DOWNLOAD_CONTRACT.maximumBatchChunks) {
    throw new Error("typed-download-batch-invalid");
  }
  for (const page of value) {
    if (admitSegmentedDownloadChunk(page) === undefined) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.chunkType);
  }
  return value;
}

''' + marker)

def kernel(source):
    return once(source, 'readonly tag: "chunk"; readonly val: Uint8Array } | { readonly tag: "complete" | "pending" | "unknown"', 'readonly tag: "chunks"; readonly val: readonly Uint8Array[] } | { readonly tag: "complete" | "pending" | "unknown"')

def funded(source):
    source = once(source, 'export type OriginalTypedDownloadRead = { readonly tag: "chunk"; readonly val: Uint8Array }', 'export type OriginalTypedDownloadRead = { readonly tag: "chunks"; readonly val: readonly Uint8Array[] }')
    return once(source, "Returns one typed download page only after authenticating the issued receipt.", "Returns one bounded typed-download batch only after authenticating the issued receipt.")

def shard(source):
    return once(source, 'export { admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId, SEGMENTED_DOWNLOAD_CONTRACT, SEGMENTED_DOWNLOAD_REFUSAL }',
        'export { admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId, admitTypedDownloadBatch, SEGMENTED_DOWNLOAD_CONTRACT, SEGMENTED_DOWNLOAD_REFUSAL }')

def public_entry(source):
    return once(source, "admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId", "admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId, admitTypedDownloadBatch")

def segmented_sink(source):
    source = once(source, "import { admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId,",
        "import { admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId, admitTypedDownloadBatch,")
    return once(source, '''      if (result.tag !== "chunk") throw new Error("typed-download-read-invalid");
      pending = 0;
      const chunk = admitSegmentedDownloadChunk(result.val);
      if (chunk === undefined) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.chunkType);
      if (++taken > SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.outstandingOverCap);
      sourceBytes += chunk.byteLength;
      if (sourceBytes > maximum) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.totalOverCap);
      if (encoding === "identity") await sink.write(chunk);
      else {
        const available = tail + asciiChunk(chunk), complete = Math.max(0, available.length - (available.length % 4) - 4);
        if (complete > 0) await sink.write(decodeBase64Block(available.slice(0, complete), false));
        tail = available.slice(complete);
      }''',
        '''      if (result.tag !== "chunks") throw new Error("typed-download-read-invalid");
      const pages = admitTypedDownloadBatch(result.val);
      pending = 0;
      taken += pages.length;
      if (taken > SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.outstandingOverCap);
      for (const page of pages) sourceBytes += page.byteLength;
      if (sourceBytes > maximum) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.totalOverCap);
      for (const page of pages) {
        options.assertCurrent?.();
        const aborted = segmentedAbortReason(options.signal);
        if (aborted !== undefined) throw aborted;
        if (encoding === "identity") await sink.write(page);
        else {
          const available = tail + asciiChunk(page);
          const complete = Math.max(0, available.length - (available.length % 4) - 4);
          if (complete > 0) await sink.write(decodeBase64Block(available.slice(0, complete), false));
          tail = available.slice(complete);
        }
      }''')

def signed_presentation(source):
    source = once(source, '        if (result.tag === "chunk") return { tag: "chunk", val: Uint8Array.from(result.bytes) };',
        '        if (result.tag === "chunks") return { tag: "chunks", val: result.pages };')
    return once(source, '        if (result.tag === "chunk" || result.tag === "complete")',
        '        if (result.tag === "chunks" || result.tag === "complete")')

def custody_tests(source):
    assert source.count('tag: "chunk", val: new Uint8Array([') == 3
    source = source.replace('tag: "chunk", val: new Uint8Array([1])', 'tag: "chunks", val: [new Uint8Array([1, 2]), new Uint8Array([3])]') 
    source = source.replace('tag: "chunk", val: new Uint8Array([255])', 'tag: "chunks", val: [new Uint8Array([255])]')
    marker = '  test("accepted retirement retains failed funded poll without repeating transfer", async () => {'
    return once(source, marker,
        '''  test("mid-batch cancellation stops later pages and retires the captured output", async () => {
    const owner = new TypedDownloadRetirementOwner(), abort = new AbortController();
    const written: number[] = [], retired: TypedDownloadOrigin[] = [];
    const port: TypedDownloadPort = {
      drive: async () => {},
      read: async () => ({ tag: "chunks", val: [Uint8Array.of(1), Uint8Array.of(2)] }),
      retire: async origin => { retired.push(origin); return "accepted"; },
    };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, {
      signal: abort.signal,
      sinkFactory: async () => sink(async page => { written.push(...page); abort.abort("between pages"); }),
    })).rejects.toBe("between pages");
    expect(written).toEqual([1]);
    expect(retired).toEqual([token]);
  });
  test("validates the entire funded batch before writing any page", async () => {
    const owner = new TypedDownloadRetirementOwner();
    const written: Uint8Array[] = [];
    const port: TypedDownloadPort = {
      drive: async () => {},
      read: async () => ({ tag: "chunks", val: [Uint8Array.of(1), new Uint8Array()] }),
      retire: async () => "accepted",
    };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, {
      sinkFactory: async () => sink(async page => { written.push(page); }),
    })).rejects.toThrow("segmented-download-chunk-empty");
    expect(written).toEqual([]);
  });
''' + marker)

def schema(source):
    source = once(source, '    "chunkBytes",', '    "chunkBytes",\n    "maximumBatchChunks",')
    return once(source, '    "maximumOutstandingChunks": {',
        '    "maximumBatchChunks": {\n      "const": 16\n    },\n    "maximumOutstandingChunks": {')

def fixture_policy(source):
    return once(source, '    "chunkBytes": 4096,', '    "chunkBytes": 4096,\n    "maximumBatchChunks": 16,')

def write_stage():
    with ZipFile(source_path) as source, ZipFile(capture_path) as peer:
        manifest = json.loads(source.read("stage.json"))
        guard = json.loads(peer.read("manifest.json"))
        assert not guard["guardFailures"]
        changes = {}

        def edit(path, transform):
            row = guard["effective"].get(path, {})
            exact = row.get("sha256") if row.get("operation") == "put" else None
            if path in manifest["outputs"]:
                assert manifest["bases"][path] == exact
                payload = source.read("tree/" + path)
                assert sha256(payload).hexdigest() == manifest["outputs"][path]
            else:
                assert exact is not None, path
                payload = peer.read("peer/" + exact)
                assert sha256(payload).hexdigest() == exact
            replacement = transform(payload.decode()).encode()
            assert replacement != payload, path
            changes[path] = replacement
            manifest["bases"][path] = exact
            manifest["outputs"][path] = sha256(replacement).hexdigest()

        for path, transform in (
            (leaf, contract), (policy, schema), (fixture, fixture_policy),
            (actor_package, public_entry), (framework_package, public_entry), (framework_leaf, public_entry),
        ):
            edit(path, transform)
        for suffix, transform in (
            ("/🎠️kernel/⚡️effect/🟦️.ts", kernel), ("/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts", funded),
            ("/🔨️modules/🎭️actor/📮️shard-client/🟦️.ts", shard), ("/📤️SegmentedDownload/🟦️.ts", segmented_sink),
            ("/📤️SegmentedDownload/typed-custody.test.ts", custody_tests),
            ("/🟢️request-service-operation/🟦️.ts", signed_presentation),
        ):
            candidates = [name for name in manifest["outputs"] if name.endswith(suffix)]
            assert len(candidates) == 1, (suffix, candidates)
            path, = candidates
            edit(path, transform)
        manifest.update(id=name, parent={"name": source_path.name, "sha256": base_hash})
        result = generated / (name + ".zip")
        buffer = BytesIO()
        with ZipFile(buffer, "w") as archive:
            archive.writestr(ZipInfo("stage.json"), json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
            for part, checksum in sorted(manifest["outputs"].items()):
                payload = changes[part] if part in changes else source.read("tree/" + part)
                assert sha256(payload).hexdigest() == checksum, part
                archive.writestr(ZipInfo("tree/" + part), payload, compress_type=ZIP_DEFLATED)
        temp = result.with_suffix(".pending")
        with temp.open("xb") as file:
            try:
                file.write(buffer.getbuffer())
                file.flush()
                os.link(temp, result)
            finally:
                temp.unlink()
        print(sha256(result.read_bytes()).hexdigest(), len(manifest["outputs"]), len(changes))

if __name__ == "__main__":
    write_stage()
