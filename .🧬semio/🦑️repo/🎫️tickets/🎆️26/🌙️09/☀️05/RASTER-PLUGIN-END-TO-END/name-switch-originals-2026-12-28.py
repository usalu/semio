"""🏷️ Switches document originals and referenced payloads to the blob store's name (byte-tree root and size), TypeScript and
shared fixtures, in one go: every replacement is checked first and nothing is written unless all of them fit.
Run: python3 -I name-switch-originals-2026-12-28.py <tree root>. Not before the Rust side lands in the same pass."""
import io, sys

ROOT = sys.argv[1].rstrip("/") + "/🧰️framework/"
MODULES = ROOT + "🛍️products/💻️os/🔨️modules/"
HELPERS = MODULES + "📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/"
EFFECT = MODULES + "📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/local-original-effect.ts"
TRANSFER = MODULES + "🏪️store/👷️worker/🫥️payload-transfer/"
PAYLOAD = ROOT + "🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/"
BYTES = "🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts"
files = {}


def edit(path, old, new, count=1):
    text = files.get(path) or io.open(path, encoding="utf-8").read()
    if text.count(old) != count:
        sys.exit(f"{path}: expected {count} of {old[:70]!r}, found {text.count(old)}")
    files[path] = text.replace(old, new)


store = HELPERS + "🟦️.ts"
edit(store, 'import { Blake3Hasher } from "@semio-tech/framework-hash";\n', "")
edit(store, "writeByteFile, type ByteReference }", "parseStoredReferenceLine, storedReferenceLine, writeByteFile, type ByteReference }")
edit(store, "/** 🗄️ Keeps one original and answers its BLAKE3 address as 64 hex digits. */", "/** 🗄️ Keeps one original and answers its name, the reference line of its byte file. */")
edit(store, "const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => byte.toString(16).padStart(2, \"0\")).join(\"\");\n", "")
edit(store, "progress: (done: number, total: number) => void, read: (window: Uint8Array) => void)", "progress: (done: number, total: number) => void)")
edit(store, "        const window = new Uint8Array(await file.slice(from, to).arrayBuffer());\n        read(window);\n        return window;\n", "        return new Uint8Array(await file.slice(from, to).arrayBuffer());\n")
edit(store, "        const hasher = new Blake3Hasher();\n", "")
edit(store, "          const original = await write(file, pending, signal, progress, (window) => hasher.update(window));\n          const address = hex(hasher.digest());\n", "          const original = await write(file, pending, signal, progress);\n          const address = original.reference.root;\n")
edit(store, "write(new Blob([preview as Uint8Array<ArrayBuffer>]), pending, signal, () => undefined, () => undefined)", "write(new Blob([preview as Uint8Array<ArrayBuffer>]), pending, signal, () => undefined)")
edit(store, "          return address;\n        } finally {", "          return storedReferenceLine([original.reference])!;\n        } finally {")
edit(store, '        const address = selector.hash.replace(/^blake3:/, "");\n', '        const [named, ...rest] = parseStoredReferenceLine(selector.hash) ?? [];\n        if (named === undefined || rest.length > 0 || !("byteSize" in named)) throw new Error(DOCUMENT_ORIGINAL_MISSING);\n        const address = named.root;\n')
edit(store, "        if (file === null) throw new Error(DOCUMENT_ORIGINAL_MISSING);\n        if (documentId", "        if (file === null || filed(names, ORIGINAL, address)?.byteSize !== named.byteSize) throw new Error(DOCUMENT_ORIGINAL_MISSING);\n        if (documentId")

edit(EFFECT, "expectedHash?: unknown;", "expectedHash?: unknown; expectedSize?: unknown;")
edit(EFFECT, 'const hash = `blake3:${Array.from(expected, (byte) => byte.toString(16).padStart(2, "0")).join("")}`;', 'const root = Array.from(expected, (byte) => byte.toString(16).padStart(2, "0")).join("");\n        const hash = storedReferenceLine([{ root, byteSize: Number(val.expectedSize) }])!;')
edit(EFFECT, 'import type { CanvasOriginalPort,', 'import { storedReferenceLine } from "../../../../../../../../' + BYTES + '";\nimport type { CanvasOriginalPort,')

test = HELPERS + "🧪️tests/🟦️.ts"
edit(test, "const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString(\"hex\");\n", '''const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const rootOf = (bytes: Uint8Array): string => {
  const chunks = Array.from({ length: Math.ceil(bytes.length / 65_536) }, (_, chunk) => blake3(bytes.subarray(chunk * 65_536, (chunk + 1) * 65_536)));
  return hex(chunks.length === 1 ? chunks[0]! : blake3(Buffer.concat(chunks)));
};
const nameOf = (bytes: Uint8Array) => `${rootOf(bytes)}:${bytes.length}b`;
''')
edit(test, "is kept under its BLAKE3 address and", "is kept under its store name and")
edit(test, "assert.equal(address, hex(blake3(bytes)));", "assert.equal(address, nameOf(bytes));")
edit(test, "hash: `blake3:${address}` }, new AbortController().signal);\n    assert.equal(request.length", "hash: address }, new AbortController().signal);\n    assert.equal(request.length")
edit(test, 'hash: `blake3:${"0".repeat(64)}` }', 'hash: `${"0".repeat(64)}:1b` }')
edit(test, "hash: `blake3:${hex(blake3(bytes))}` };", "hash: nameOf(bytes) };")
edit(test, "expectedHash: blake3(bytes) } }", "expectedHash: blake3(bytes), expectedSize: bytes.length } }")
edit(test, "hex(opened.subarray(17))], [1, 49, 40_000n, address]);", "hex(opened.subarray(17))], [1, 49, 40_000n, address.slice(0, 64)]);")
edit(test, "hash: `blake3:${address}`, ...(side", "hash: address, ...(side")
edit(test, 'open({ linkId: "link", hash: `blake3:${address}` }, new AbortController().signal);\n', 'open({ linkId: "link", hash: address }, new AbortController().signal);\n')

reference = PAYLOAD + "🟦️.ts"
edit(reference, 'import { blake3Hex } from "../../../../../🔏️hash/🟦️.ts";', 'import { byteReferenceOf } from "../../../../🎮️mutation/🧱️byte-reference/🟦️.ts";')
edit(reference, "const hash = blake3Hex(payload);", "const hash = byteReferenceOf(payload).root;")
edit(reference, "if (blake3Hex(bytes) !== reference.hash)", "if (byteReferenceOf(bytes).root !== reference.hash)")

transfer = TRANSFER + "🟦️.ts"
edit(transfer, 'import { blake3Hex } from "../../../../../../🔨️modules/🔏️hash/🟦️.ts";', 'import { byteReferenceOf } from "../../../../../../' + BYTES + '";')
edit(transfer, "if (blake3Hex(loaded) !== hash)", "if (byteReferenceOf(loaded).root !== hash)")

tree = '''const rootOf = (bytes: Uint8Array): Uint8Array => {
  const chunks = Array.from({ length: Math.ceil(bytes.length / 65_536) }, (_, chunk) => blake3(bytes.subarray(chunk * 65_536, (chunk + 1) * 65_536)));
  return chunks.length === 1 ? chunks[0]! : blake3(Uint8Array.from(chunks.flatMap((chunk) => [...chunk])));
};

'''
reference_test = PAYLOAD + "🧪️tests/🟦️.ts"
edit(reference_test, 'describe("referenced payloads", () => {', tree + 'describe("referenced payloads", () => {')
edit(reference_test, "expect(bytesToHex(blake3(bytes))).toBe(row.hash);", "expect(bytesToHex(rootOf(bytes))).toBe(row.hash);")
http = TRANSFER + "🧪️tests/🛰️http/🟦️.ts"
edit(http, "if (bytesToHex(blake3(body)) !== hash) return end(400);", "const leaves = Array.from({ length: Math.ceil(body.length / 65_536) }, (_, chunk) => blake3(body.subarray(chunk * 65_536, (chunk + 1) * 65_536)));\n      if (bytesToHex(leaves.length === 1 ? leaves[0]! : blake3(Uint8Array.from(leaves.flatMap((chunk) => [...chunk])))) !== hash) return end(400);")

rows = PAYLOAD + "🧫️fixtures/🔣️.json"
for old, new in (
    ("c0247ffc0b88a280a56986c545abd678a5e15883a03df824378a3b333aff3d9f", "2d2f105b9569d6cb9f18160acb9d4bc6d0f0aa76407d74185120eda756a46f68"),
    ("c047f74b3f3f95e9ceb543ae75682f72f58ae80418100bb92465f4b2e53be824", "e76bee56b69f8b04734c74f3ad09fb040f95faa34234663c5da3f46cffcc61ff"),
    ("8655b4d1be338c52aaebc741e1c3d40b6c4a8c63c41ae0be11584f28c59749e4", "03a89bbceea6d6a5c4e5ddfbf3bc370d5fb0af270cb13d6cc09203e1df40ce76"),
):
    edit(rows, old, new, 2)

for path, text in files.items():
    io.open(path, "w", encoding="utf-8").write(text)
print(f"switched {len(files)} files")
