/** 📦 Checks linked-asset byte custody in a Layout package downloaded from the app. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
const { unzipSync, strFromU8 } = createRequire(import.meta.url)("fflate");

const validMember = name => typeof name === "string" && /^assets\/[a-f0-9]{64}$/.test(name);
const hash = bytes => "sha256:" + createHash("sha256").update(bytes).digest("hex");

export function validatePackageAssets(bytes, expected) {
  assert.ok(expected.length > 0, "fixture must have a genuine source asset");
  const entries = unzipSync(bytes);
  const json = name => {
    assert.ok(Object.hasOwn(entries, name), "ZIP member missing: " + name);
    return JSON.parse(strFromU8(entries[name]));
  };
  const manifest = json("package-manifest.json");
  assert.equal(manifest.schema, "layout.package-manifest/v1");
  assert.equal(manifest.document, "document.json");
  assert.equal(manifest.preflight, "preflight-report.json");
  const document = json(manifest.document);
  json(manifest.preflight);
  const seen = new Set();
  for (const { id, digest } of expected) {
    const rows = manifest.links.filter(link => link.id === id);
    assert.equal(rows.length, 1, id + " must have one manifest link");
    const link = rows[0];
    assert.ok(document.links.some(row => row.id === id), id + " must stay referenced by the document");
    assert.equal(link.missing, false, id + " was resolved for this fixture");
    assert.ok(validMember(link.member), id + " must name a safe asset member");
    assert.equal(link.member, "assets/" + digest.slice(7), id + " member must address its source digest");
    assert.ok(Object.hasOwn(entries, link.member), id + " must carry bytes in the ZIP");
    assert.equal(hash(entries[link.member]), digest, id + " must contain the selected source bytes");
    assert.equal(link.hash, digest, id + " manifest digest must describe the contained bytes");
    seen.add(link.member);
  }
  assert.deepEqual(Object.keys(entries).filter(name => name.startsWith("assets/")).sort(), [...seen].sort());
  return { linkedAssets: expected.length, payloads: seen.size };
}
