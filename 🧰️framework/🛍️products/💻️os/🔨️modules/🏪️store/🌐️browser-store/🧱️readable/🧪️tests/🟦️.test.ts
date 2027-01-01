import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import cases from "./🔣️.json" with { type: "json" };
import { beyondStorageV1 } from "../🟦️.ts";
import { encodeDocumentArchiveBytes } from "../../../../../../../🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import archiveLanes from "./archive-lanes.json" with { type: "json" };


test("the browser ordinal limit agrees with an independent byte pattern", () => {
  const oracle = spawnSync(process.platform === "win32" ? "python" : "python3", ["-I", "-c", `
import json, re, sys
rows = json.load(sys.stdin)
pattern = re.compile(rb"edit-[0-9a-f]{16}#([0-9]+)")
print(json.dumps([any(int(match) >= 65536 for match in pattern.findall(b"x" * row["padding"] + row["suffix"].encode())) for row in rows]))
`], { input: JSON.stringify(cases), encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row => row.refused));
  for (const row of cases) expect(beyondStorageV1(new TextEncoder().encode("x".repeat(row.padding) + row.suffix)), row.name).toBe(row.refused);
});

test("checking a readable byte archive does not make a whole text copy", () => {
  const original = String.fromCharCode;
  let converted = 0;
  let refused: boolean;
  String.fromCharCode = (...codes) => { converted += codes.length; return original(...codes); };
  try { refused = beyondStorageV1(new Uint8Array(4 * 1024 * 1024)); }
  finally { String.fromCharCode = original; }
  expect(refused).toBe(false);
  expect(converted).toBe(0);
});

test("only fields capable of holding History affect the canonical archive limit", () => {
  const marker = "edit-0011223344556677#65536";
  const bytes = new TextEncoder().encode(marker);
  const archives = archiveLanes.map(({lane}) => {
    if (lane === "unframed") return bytes;
    const reference = {artifact_id: lane === "metadata" ? marker : "fixture", artifact_kind: "test", standard: "1", subset: "any"};
    return encodeDocumentArchiveBytes({
      parent_pack: lane === "snapshot" ? bytes : Uint8Array.of(7),
      parent_spr: lane === "history" ? bytes : new Uint8Array(),
      members: lane === "metadata" || lane === "member" ? [{
        ordinal: 1,
        reference,
        owner: {parent: reference, slot: "fixture", child_id: reference.artifact_id},
        envelope_pack: lane === "member" ? bytes : Uint8Array.of(7),
      }] : [],
    });
  });
  const oracle = spawnSync("repo", ["tools", "exec", "--light", "python3", "--", "-I", "-c", `
import io, json, re, sys
pattern = re.compile(rb"edit-[0-9a-f]{16}#([0-9]+)")
def read_number(source):
    result = shift = 0
    while True:
        picked = source.read(1)[0]
        result += (picked & 127) << shift
        if picked < 128:
            return result
        shift += 7
def read_field(source):
    return source.read(read_number(source))
def measured_lanes(raw):
    source = io.BytesIO(bytes(raw))
    if source.read(1) != bytes([1]):
        return [bytes(raw)]
    read_field(source)
    chosen = [read_field(source)]
    for _ in range(read_number(source)):
        read_number(source)
        for _ in range(10):
            read_field(source)
        chosen.append(read_field(source))
    return chosen
print(json.dumps([any(int(n) >= 65536 for lane in measured_lanes(raw) for n in pattern.findall(lane)) for raw in json.load(sys.stdin)]))
`], {input: JSON.stringify(archives.map(archive => Array.from(archive))), encoding: "utf8"});
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(archiveLanes.map(row => row.refused));
  for (const [index, row] of archiveLanes.entries()) expect(beyondStorageV1(archives[index]!), row.lane).toBe(row.refused);
});
