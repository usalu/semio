import { expect, test } from "bun:test";

const root = process.cwd() + "/🧰️framework/🔨️modules/";
const bytes = await import(root + "📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts");
const query = await import(root + "🌐️browser-bundle/🔍️document-query/current-byte-files.ts");

test("current byte windows match Blob slices and reject a changed snapshot", async () => {
  const contents = Uint8Array.from({ length: 70031 }, (_, index) => (index * 17 + 3) % 256);
  const stored = new Map<string, Uint8Array>();
  const file = await bytes.writeByteFile(contents.length, async (from, to) => contents.slice(from, to), async blobs => {
    for (const blob of blobs) stored.set(blob.hash, blob.bytes.slice());
  });
  const url = bytes.byteFileUrl(file)!;
  let revision = "a".repeat(64);
  const receipt = async (target: string) => JSON.stringify({ version: 1, generation: "1", incarnation: "1", revision, references: target === "identity" ? [] : [target.slice(bytes.BYTE_FILE_URL_SCHEME.length)] });
  const reader = await query.beginCurrentByteFileReadV1(receipt, async hash => stored.get(hash), { signal: new AbortController().signal, active: () => true }, revision);
  for (const [from, to] of [[0, 0], [1, 21], [65530, 65550], [69990, 70031]]) {
    const expected = new Uint8Array(await new Blob([contents]).slice(from, to).arrayBuffer());
    expect(await reader.readRange(url, from, to, contents.length)).toEqual(expected);
  }
  revision = "b".repeat(64);
  await expect(reader.readRange(url, 0, 1, 1)).rejects.toThrow("current-byte-references.changed");
});
