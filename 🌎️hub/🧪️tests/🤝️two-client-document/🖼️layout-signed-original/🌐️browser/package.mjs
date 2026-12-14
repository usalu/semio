/** 📦 Checks linked-asset byte custody in a Layout package downloaded from the app. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
const { unzipSync, strFromU8 } = createRequire(import.meta.url)("fflate");

const validMember = name => typeof name === "string" && /^assets\/[a-f0-9]{64}$/.test(name);
const hash = bytes => "sha256:" + createHash("sha256").update(bytes).digest("hex");

function readPackage(bytes) {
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
  return { entries, manifest, document, preflight: json(manifest.preflight) };
}

export function validatePackageAssets(bytes, expected) {
  assert.ok(expected.length > 0, "fixture must have a genuine source asset");
  const { entries, manifest, document } = readPackage(bytes);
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
/** 📋️ Verifies the package lists an unavailable Demo original without inventing asset bytes. */
export function validateMissingPackage(bytes, { id, path, hash, frameId }) {
  const { entries, manifest, document, preflight } = readPackage(bytes);
  assert.deepEqual(Object.keys(entries).sort(), [manifest.document, "package-manifest.json", manifest.preflight].sort(), "exact package members");
  assert.equal(document.schema, "layout.layout", "document schema");
  assert.deepEqual(document.links.map(({ id, path, hash, state }) => ({ id, path, hash, state })), [{ id, path, hash, state: "missing" }], "document missing link");
  const frames = document.pages.flatMap(page => page.frames).filter(frame => frame.id === frameId);
  assert.deepEqual(frames.map(frame => frame.linkId), [id], "document frame missing link");
  assert.deepEqual(manifest.links, [{ id, path, hash, member: null, state: "missing", missing: true }], "manifest missing link");
  assert.deepEqual(preflight, [{ kind: "missing-link", linkId: id, path }], "preflight missing link");
  return { missing: [id], payloads: 0 };
}

/** 🖼️ Verifies the exact picked bytes through the committed frame, link and downloaded Package. */
export function validatePickedImagePackage(bytes, { frameId, pageId, pixels, width, height, address }) {
  const { entries, manifest, document } = readPackage(bytes);
  const frames = document.pages.flatMap(page => page.frames.filter(frame => frame.id === frameId).map(frame => ({ pageId: page.id, frame })));
  assert.equal(frames.length, 1, "picked frame must exist in the packaged document");
  assert.equal(frames[0].pageId, pageId, "picked frame remains on the page active when its chooser opened");
  assert.equal(frames[0].frame.kind, "image", "picked frame kind");
  const linkId = frames[0].frame.linkId;
  assert.ok(linkId, "picked frame references an original");
  const links = document.links.filter(link => link.id === linkId);
  assert.equal(links.length, 1, "picked frame resolves exactly one document link");
  assert.match(address, /^blake3:[0-9a-f]{64}$/, "fixture has a canonical original address");
  assert.equal(links[0].hash, address, "document link stores the exact canonical original address");
  assert.deepEqual([links[0].width, links[0].height], [width, height], "original dimensions are preserved");
  const assets = manifest.links.filter(link => link.id === linkId);
  assert.equal(assets.length, 1, "picked link resolves exactly one manifest asset");
  const digest = hash(pixels);
  assert.equal(assets[0].missing, false, "manifest resolves the original");
  assert.equal(assets[0].member, "assets/" + digest.slice(7), "manifest names the byte-addressed member");
  assert.equal(assets[0].hash, digest, "manifest records the picked byte digest");
  assert.deepEqual(Buffer.from(entries[assets[0].member]), Buffer.from(pixels), "ZIP asset exactly matches selected file bytes");
  const referenced = new Set(manifest.links.filter(link => link.missing === false && validMember(link.member)).map(link => link.member));
  for (const name of Object.keys(entries).filter(name => name.startsWith("assets/"))) assert.ok(referenced.has(name), "unreferenced asset " + name);
  return { frameId, pageId, linkId, bytes: pixels.length, sha256: digest };
}
