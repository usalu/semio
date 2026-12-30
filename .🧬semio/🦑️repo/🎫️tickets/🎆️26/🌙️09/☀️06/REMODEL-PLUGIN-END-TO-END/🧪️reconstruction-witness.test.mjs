import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { Document, NodeIO } from "@gltf-transform/core";
import sharp from "sharp";
import fixture from "./🧫️reconstruction-witness.json" with { type: "json" };
import { reconstructionMeshWitnessV1, sameReconstructionWitnessV1 } from "./🧪️remodel-live-journey/📜️reconstruction-witness.mjs";
import { sameSavedThumbnailV1, validateJourneyEvidenceV1 } from "./📜️verify-remodel-local-site.mjs";

async function model(offset = 0, image = true, translation = 0) {
  const doc = new Document(), buffer = doc.createBuffer();
  const position = doc.createAccessor().setType("VEC3").setArray(new Float32Array(fixture.positions.map((v, i) => i === 3 ? v + offset : v))).setBuffer(buffer);
  const indices = doc.createAccessor().setType("SCALAR").setArray(new Uint16Array(fixture.indices)).setBuffer(buffer);
  const primitive = doc.createPrimitive().setAttribute("POSITION", position).setIndices(indices);
  if (image) {
    const png = await sharp({ create: { width: 2, height: 2, channels: 3, background: "red" } }).png().toBuffer();
    primitive.setMaterial(doc.createMaterial().setBaseColorTexture(doc.createTexture().setImage(png).setMimeType("image/png")));
  }
  const node = doc.createNode().setMesh(doc.createMesh().addPrimitive(primitive));
  node.setTranslation([translation, 0, 0]);
  doc.createScene().addChild(node);
  return new NodeIO().writeBinary(doc);
}

test("independent GLB parser detects changed coordinates and missing decoded texture", async () => {
  const original = await reconstructionMeshWitnessV1(await model());
  const identical = await reconstructionMeshWitnessV1(await model());
  const changed = await reconstructionMeshWitnessV1(await model(1));
  const moved = await reconstructionMeshWitnessV1(await model(0, true, 1));
  expect(original.vertices).toBe(fixture.vertices); expect(original.triangles).toBe(fixture.triangles);
  expect(sameReconstructionWitnessV1(original, identical)).toBe(true);
  expect(sameReconstructionWitnessV1(original, changed)).toBe(false);
  expect(sameReconstructionWitnessV1(original, moved)).toBe(false);
  await expect(reconstructionMeshWitnessV1(await model(0, false))).rejects.toThrow();
});

test("authored evidence requires all three matching reopened export witnesses", () => {
  const witness = { vertices: 3, triangles: 1, textures: 1, geometrySha256: "a".repeat(64) };
  const thumbnail = { width: 256, height: 256, bytes: 42, sha256: "c".repeat(64) };
  const audit = { candidateReceiptSha256: "r", runtimeManifestSha256: "m", core: { sha256: "c", bytes: 8, format: "split-gzip" } };
  const report = { url: "http://127.0.0.1", browser: "chromium", passed: true, core: { sha256: "c", candidateReceiptSha256: "r", runtimeManifestSha256: "m", browserRoute: { sha256: "c", bytes: 8, split: true, contentType: "application/octet-stream" } }, steps: [
    { id: "export-mesh", status: "passed", details: { witness } },
    { id: "document", status: "passed", details: { importedExport: witness } },
    { id: "shell-reopen-reconstruction", status: "passed", details: { before: { photos: 36 }, reloaded: { cover: true, ms: 59000 }, listed: { cover: true, ms: 60000 }, reloadedExport: witness, listedExport: witness, beforeThumbnail: thumbnail, listedThumbnail: thumbnail } },
  ] };
  const verify = () => validateJourneyEvidenceV1(report, { audit, origin: report.url, browser: "chromium", steps: report.steps.map(row => row.id) });
  expect(verify).not.toThrow();
  for (const [row, key] of [[1,"importedExport"], [2,"reloadedExport"], [2,"listedExport"]]) {
    report.steps[row].details[key] = { ...witness, geometrySha256: "b".repeat(64) }; expect(verify).toThrow();
    delete report.steps[row].details[key]; expect(verify).toThrow();
    report.steps[row].details[key] = witness;
  }
  const details = report.steps[2].details;
  const db = new Database(":memory:");
  try {
    const withinDeadline = db.query("select typeof(?1) in ('integer','real') and ?1 between 0 and 60000 accepted");
    for (const route of ["reloaded", "listed"]) {
      const current = details[route].ms;
      for (const ms of [null, 0, 59999, 60000, 60001, -1, "1000"]) {
        details[route].ms = ms;
        const accepted = Boolean(withinDeadline.get(ms).accepted);
        if (accepted) expect(verify).not.toThrow();
        else expect(verify).toThrow();
      }
      details[route].ms = current;
    }
  } finally { db.close(); }
});

test("saved thumbnail identity and bounds agree with SQLite", () => {
  const db = new Database(":memory:");
  try {
    const query = db.query(`select ?1 between 32 and 256 and ?2 between 32 and 256 and
      ?3 between 33 and 1048576 and ?1=?4 and ?2=?5 and ?3=?6 and ?7=?8 accepted`);
    const exact = fixture.thumbnail;
    for (const row of fixture.thumbnails) {
      const after = { ...exact, ...row.after };
      const oracle = query.get(after.width, after.height, after.bytes, exact.width, exact.height, exact.bytes, after.sha256, exact.sha256);
      expect(Boolean(oracle.accepted), row.kind).toBe(row.accepted);
      expect(sameSavedThumbnailV1(exact, after), row.kind).toBe(row.accepted);
    }
    expect(sameSavedThumbnailV1(exact, undefined)).toBe(false);
  } finally { db.close(); }
});
