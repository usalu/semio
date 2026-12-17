"""📦 Stage the coordinator-based segmented download cancellation and decode changes."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-export-browser-download-dec13"
packed = generated / "wgpu-mounted-draw-export-output-regression-dec13.zip"
capture = generated / "wgpu-mounted-draw-export-output-regression-dec13-browser-download-contract-dependencies-peer.zip"
source_path, test_path, _ = json.loads((ticket / "draw-browser-download-ports-dec13.json").read_text())

def digest(value):
    return sha256(value).hexdigest()

def replace(value, previous, updated):
    assert value.count(previous) == 1, previous
    return value.replace(previous, updated, 1)

parent_hash = digest(packed.read_bytes())
assert parent_hash == "484cd46d54a7fe003ba87a30815a5ca8737b28608d0bef4e7a908a0c0c5e849d"
with ZipFile(packed) as source, ZipFile(capture) as peer:
    final = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    final["id"] = name
    final["parent"] = {"name": packed.name, "sha256": parent_hash}
    staged = {}
    unified = []
    for path, checksum in (
        (source_path, "bf5849b205b10edcbd02c9fc776457044a588a0aa18f4738ee250c5df9f32f77"),
        (test_path, "aafdaa00ec444b8e57b46fd81e8abb8cd2feed00a335abafbb6c168025ede3b6"),
    ):
        assert path not in final["bases"] and guard["effective"][path]["sha256"] == checksum
        original = peer.read("peer/" + checksum)
        assert digest(original) == checksum
        old = original.decode()
        if path == source_path:
            candidate = replace(old, """function asciiChunk(chunk: Uint8Array): string {
  let value = "";
  for (const byte of chunk) {
    if (byte > 0x7f) throw new Error("segmented-download-base64-invalid");
    value += String.fromCharCode(byte);
  }
  return value;
}

""", "")
            candidate = replace(candidate, """  return Uint8Array.from(atob(value), (character) => character.charCodeAt(0));""", """  const decoded = atob(value);
  const bytes = new Uint8Array(decoded.length);
  for (let index = 0; index < decoded.length; index += 1) bytes[index] = decoded.charCodeAt(index);
  return bytes;""")
            candidate = replace(candidate, """      const available = base64Tail + asciiChunk(admitted);""", """      const available = base64Tail + String.fromCharCode(...admitted);""")
            candidate = replace(candidate, """    if (encoding === "base64" && base64Tail.length > 0) await sink.write(decodeBase64Block(base64Tail, true));
    await sink.close();""", """    if (encoding === "base64" && base64Tail.length > 0) await sink.write(decodeBase64Block(base64Tail, true));
    const beforeCloseAbort = segmentedAbortReason(options.signal);
    if (beforeCloseAbort !== undefined) throw beforeCloseAbort;
    await sink.close();""")
        else:
            anchor = """  it("rejects an unknown-operation error before the required None terminator", async () => {"""
            test = """  it("aborts before closing if a final base64 write is cancelled", async () => {
    const controller = new AbortController();
    const events: string[] = [];
    const sink = fakeSink(events, []);
    const chunks = [bytes("YQ=="), undefined];
    await expect(drainSegmentedMediaExport("x.bin", "application/octet-stream", "9", "semio-segmented-handle-v1:base64", async () => chunks.shift(), {
      signal: controller.signal,
      sinkFactory: async () => ({
        ...sink,
        write: async chunk => {
          await sink.write(chunk);
          controller.abort(new Error("cancelled-during-final-write"));
        },
      }),
    })).rejects.toThrow("cancelled-during-final-write");
    expect(events).toEqual(["write:1", "abort"]);
  });

"""
            candidate = replace(old, anchor, test + anchor)
        staged[path] = candidate.encode()
        final["bases"][path] = checksum
        final["outputs"][path] = digest(staged[path])
        unified += difflib.unified_diff(old.splitlines(keepends=True), candidate.splitlines(keepends=True), "a/" + path, "b/" + path)
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = staged[part] if part in staged else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "draw-browser-download-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(unified)
print(digest(result.read_bytes()), len(final["outputs"]), [final["outputs"][path] for path in staged])
