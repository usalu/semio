import { expect, test } from "bun:test";
import fixture from "./rooms-export-custody-1229.json";
import { readVerifiedRoomExportsV1 } from "./rooms-compare-1229.mjs";

function exportsForOffice() {
  const buffers = new Map(fixture.exports.map(([, path, content]) => [path!, Buffer.from(content!)]));
  const read = (path: string) => buffers.get(path)!;
  const report = { name: fixture.model, files: Object.fromEntries(fixture.exports.map(([format, path]) => {
    const bytes = read(path!);
    return [format, { bytes: bytes.length, sha256: new Bun.CryptoHasher("sha256").update(bytes).digest("hex") }];
  })) };
  return { buffers, read, report };
}

test("room comparison admits only the exact independently hashed exports", () => {
  const { read, report } = exportsForOffice();
  const result = readVerifiedRoomExportsV1(fixture.model, report, read);
  expect([...result.keys()]).toEqual(fixture.exports.map(([, name]) => name));
  expect(result.get("model.ifc")?.toString()).toBe("ISO-10303-21");
  expect(() => readVerifiedRoomExportsV1("house", report, read)).toThrow("house");
});

test("incomplete reports, page errors and same-size stale exports are refused", () => {
  const { buffers, read, report } = exportsForOffice();
  expect(() => readVerifiedRoomExportsV1(fixture.model, { ...report, pageErrors: ["crash"] }, read)).toThrow("crash");
  expect(() => readVerifiedRoomExportsV1(fixture.model, { ...report, stopped: "interrupted" }, read)).toThrow("interrupted");
  const errors = { ...report, files: { ...report.files, [fixture.declaredBadFormat]: { failed: "cancelled" } } };
  expect(() => readVerifiedRoomExportsV1(fixture.model, errors, read)).toThrow("cancelled");
  expect(buffers.get(fixture.tamperedFile)?.length).toBe(fixture.sameLengthReplacement.length);
  buffers.set(fixture.tamperedFile, Buffer.from(fixture.sameLengthReplacement));
  expect(() => readVerifiedRoomExportsV1(fixture.model, report, read)).toThrow(fixture.tamperedFile);
});
