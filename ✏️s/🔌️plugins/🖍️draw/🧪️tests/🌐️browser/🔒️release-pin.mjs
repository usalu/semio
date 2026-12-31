import assert from "node:assert/strict";
import { createHash } from "node:crypto";

/** 🔒️ Verifies the response bytes before admitting any values from the release inventory. */
export function parseReleaseManifestV1(bytes, manifestSha256) {
  const body = Buffer.from(bytes);
  if (manifestSha256 !== undefined) {
    assert(/^[a-f0-9]{64}$/u.test(manifestSha256), "Draw acceptance needs a SHA-256 manifest pin");
    assert.equal(createHash("sha256").update(body).digest("hex"), manifestSha256, "Draw release manifest SHA-256 changed");
  }
  return JSON.parse(body.toString("utf8"));
}

/** 🧾️ Admits the staged identity before launch and the exact manifest the app requests on boot. */
export function validateReleasePinV1(manifest, pin) {
  assert(manifest?.schema === "semio.release/v1" && manifest.kind === "release", "Draw acceptance requires a production release");
  const entry = manifest.entry;
  assert(typeof entry === "string" && entry.startsWith("assets/") && entry.endsWith(".js")
    && entry.split("/").every(segment => /^[a-z0-9_-][a-z0-9._-]*$/iu.test(segment)), "Draw release has an invalid entry");
  return validateManifestIdentity(manifest, pin);
}

/** 🥾 Requires the pinned preview identity used to start a local upgrade journey. */
export function validatePreviewBaselinePinV1(manifest, pin) {
  assert(manifest?.schema === "semio.release/v1" && manifest.kind === "preview", "Draw upgrade requires a preview baseline");
  assert(typeof manifest.entry === "string" && /^🧶️bundles\/🌐️-[A-Za-z0-9_-]+\.js$/u.test(manifest.entry),
    "Draw preview baseline has an invalid entry");
  return validateManifestIdentity(manifest, pin);
}

function validateManifestIdentity(manifest, pin) {
  assert(/^[a-f0-9]{64}$/u.test(pin.version), "Draw acceptance needs a SHA-256 release version pin");
  assert.equal(manifest.version, pin.version, "Draw release version changed");
  const entry = manifest.entry;
  if (pin.entry !== undefined) assert.equal(entry, pin.entry, "Draw release entry changed");
  return { version: manifest.version, entry };
}

/** 📦️ Verifies the exact executable entry response received by a Draw tab. */
export async function verifyDrawReleaseEntryV1(response, origin, manifest) {
  const url = new URL(manifest.entry, origin).href;
  const entry = manifest.files?.find(file => file.path === manifest.entry);
  assert(entry, "entry is not in the release inventory");
  assert.equal(response.url(), url, "wrong entry URL");
  if (!response.ok()) throw Error(`entry returned HTTP ${response.status()}`);
  assert.equal(response.request().redirectedFrom(), null, "entry redirect refused");
  const bytes = await response.body();
  assert.equal(bytes.byteLength, entry.bytes, "entry size changed");
  assert.equal(createHash("sha256").update(bytes).digest("hex"), entry.sha256, "entry digest changed");
}
