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
  assert(response.request().redirectedFrom() === null, "entry redirect refused");
  const bytes = await response.body();
  assert.equal(bytes.byteLength, entry.bytes, "entry size changed");
  assert.equal(createHash("sha256").update(bytes).digest("hex"), entry.sha256, "entry digest changed");
}

/** 🥾 Rejects an unsuccessful or redirected root navigation before waiting for its boot requests. */
export function requireDrawLaunchResponseV1(response, manifestUrl) {
  assert(response, "launch returned no document");
  if (!response.ok()) {
    const status = response.status();
    if ([301, 302, 303, 307, 308].includes(status)) throw Error("launch redirect refused");
    throw Error(`launch returned HTTP ${status}`);
  }
  assert(response.request().redirectedFrom() === null, "launch redirect refused");
  const actual = new URL(response.url());
  const root = new URL(".", manifestUrl);
  const index = new URL("index.html", root);
  assert(actual.origin === root.origin && (actual.pathname === root.pathname || actual.pathname === index.pathname),
    "launch document outside the pinned site root");
  return response;
}

/** 📄 Verifies the HTML document delivered to the Draw tab. */
export async function verifyDrawReleaseDocumentV1(response, manifest) {
  const document = manifest.files?.find(file => file.path === "index.html");
  assert(document, "launch document is not in the release inventory");
  const bytes = await response.body();
  assert.equal(bytes.byteLength, document.bytes, "launch document size changed");
  assert.equal(createHash("sha256").update(bytes).digest("hex"), document.sha256, "launch document digest changed");
}

/** 🧭️ Collects only the executable and manifest responses requested by the committed Draw launch. */
export async function observeDrawLaunchV1(page, manifestUrl, entry, action) {
  const entryUrl = new URL(entry, manifestUrl).href;
  const mainFrame = page.mainFrame();
  const expected = new Set([manifestUrl, entryUrl]);
  const requests = new Map();
  const replies = new Map();
  const ready = Promise.withResolvers();
  let navigation, document, committed = false;
  const finish = () => {
    if (committed && document && replies.size === expected.size) ready.resolve({ navigation: document, manifestResponse: replies.get(manifestUrl), entryResponse: replies.get(entryUrl) });
  };
  const onRequest = request => {
    if (request.isNavigationRequest() && request.frame() === mainFrame) {
      navigation = request;
      document = undefined;
      committed = false;
      requests.clear();
      replies.clear();
    } else if (committed && expected.has(request.url()) && request.frame() === mainFrame) {
      requests.set(request, request.url());
    }
  };
  const onResponse = response => {
    const request = response.request();
    if (request === navigation) {
      try { document = requireDrawLaunchResponseV1(response, manifestUrl); }
      catch (error) { ready.reject(error); }
    } else {
      const url = requests.get(request);
      requests.delete(request);
      if (url !== undefined && !replies.has(url)) replies.set(url, response);
    }
    finish();
  };
  const onNavigation = frame => {
    if (frame === mainFrame && navigation) {
      const address = new URL(frame.url());
      address.hash = "";
      if (address.href === navigation.url()) committed = true;
      finish();
    }
  };
  const onFailure = request => {
    if (request === navigation || requests.has(request)) {
      ready.reject(new Error(`Draw launch request failed for ${request.url()}: ${request.failure()?.errorText ?? "no response"}`));
    }
  };
  const onClose = () => ready.reject(new Error("Draw page closed during launch"));
  const timer = setTimeout(() => {
    const waiting = [!document && "document", !committed && "navigation commit", ...[...expected].filter(url => !replies.has(url))].filter(Boolean);
    ready.reject(new Error(`Timed out waiting for Draw launch: ${waiting.join(", ")}`));
  }, 90000);
  page.on("request", onRequest);
  page.on("response", onResponse);
  page.on("requestfailed", onFailure);
  page.on("framenavigated", onNavigation);
  page.on("close", onClose);
  try {
    const [responses] = await Promise.all([ready.promise, Promise.resolve().then(action)]);
    return responses;
  } finally {
    clearTimeout(timer);
    page.off("request", onRequest);
    page.off("response", onResponse);
    page.off("requestfailed", onFailure);
    page.off("framenavigated", onNavigation);
    page.off("close", onClose);
  }
}

/** 🧾️ Verifies the pinned release launch before running the browser journey. */
export async function pinnedNavigationV1(page, manifestUrl, pin, validate, action) {
  const { navigation, manifestResponse, entryResponse } = await observeDrawLaunchV1(page, manifestUrl, pin.entry, action);
  assert(manifestResponse.ok() && manifestResponse.request().redirectedFrom() === null, "The page must read the exact release response");
  const manifest = parseReleaseManifestV1(await manifestResponse.body(), pin.manifestSha256);
  validate(manifest, pin);
  await Promise.all([
    verifyDrawReleaseDocumentV1(navigation, manifest),
    verifyDrawReleaseEntryV1(entryResponse, manifestUrl, manifest),
  ]);
}
