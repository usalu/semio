/** 🧭️ Stages an already authorized session in one tab and opens the actual Space artifact row. */
import assert from "node:assert/strict";
import { HUB_SESSION_CAPABILITY_STORAGE_KEY_V1, parseHubOriginV1, parseHubSessionCapabilityV1, writeHubSessionCapabilityV1 } from "@semio-tech/framework/directory/sign-in";

export function signedSpacePath(spaceId) {
  assert.ok(typeof spaceId === "string" && spaceId.length > 0, "signed space identity is required");
  return "/spaces/" + encodeURIComponent(spaceId);
}

export function parseSignedSession(source, hubOrigin) {
  assert.ok(typeof source === "string" && source.length > 0, "an authorized browser session is required");
  assert.ok(typeof hubOrigin === "string" && parseHubOriginV1(hubOrigin) === hubOrigin, "a canonical Hub origin is required");
  const capability = parseHubSessionCapabilityV1(source, hubOrigin);
  assert.ok(capability, "the browser session does not match the authorized Hub");
  return capability;
}

export function signedSessionFromEnvironment(environment) {
  return parseSignedSession(environment.SEMIO_SIGNED_SESSION_CAPABILITY, environment.SEMIO_SIGNED_HUB_ORIGIN);
}

/** 🌍️ Projects the verified Hub origin into the Vite builder's actual input. */
export function signedPlaygroundEnvironmentV1(environment) {
  const session = signedSessionFromEnvironment(environment);
  return Object.freeze({ S_HUB_URL: session.origin, SEMIO_SIGNED_DOCUMENT_PATH: signedSpacePath(environment.SEMIO_SIGNED_SPACE_ID) });
}

export async function stageSignedDocument(page, target, capability, spaceId, documentId) {
  assert.ok(typeof documentId === "string" && documentId.length > 0, "signed document identity is required");
  const hubOrigin = parseHubOriginV1(capability.origin);
  assert.equal(hubOrigin, capability.origin, "the Hub origin must be canonical");
  const serialized = new Map();
  writeHubSessionCapabilityV1({ setItem: (key, value) => serialized.set(key, value), getItem: key => serialized.get(key) ?? null }, capability);
  const value = serialized.get(HUB_SESSION_CAPABILITY_STORAGE_KEY_V1);
  assert.ok(parseHubSessionCapabilityV1(value, hubOrigin), "the authorized session is invalid");
  const app = new URL(target);
  assert.ok((app.protocol === "http:" || app.protocol === "https:") && !app.username && !app.password, "the browser app origin is invalid");
  await page.goto(app.origin + "/", { waitUntil: "domcontentloaded", timeout: 90000 });
  if (new URL(page.url()).origin !== app.origin) throw Error("Layout bootstrap left the owned app origin");
  await page.evaluate(({ key, value, origin }) => {
    if (location.origin !== origin) throw Error("Layout bootstrap left the owned app origin");
    sessionStorage.setItem(key, value);
  }, { key: HUB_SESSION_CAPABILITY_STORAGE_KEY_V1, value, origin: app.origin });
  const spaceUrl = app.origin + signedSpacePath(spaceId);
  await page.goto(spaceUrl, { waitUntil: "domcontentloaded", timeout: 90000 });
  if (page.url() !== spaceUrl) throw Error("Layout navigation left the authorized space route");
  const row = page.locator("[data-ui-node-key=" + JSON.stringify("artifact:" + documentId) + "]");
  await row.waitFor({ state: "attached", timeout: 180000 });
  const buttons = row.locator("button");
  for (let index = 0, count = await buttons.count(); index < count; index += 1) {
    const button = buttons.nth(index);
    const text = ((await button.getAttribute("aria-label")) ?? "") + " " + ((await button.getAttribute("title")) ?? "") + " " + ((await button.textContent()) ?? "");
    if (/^(open|öffnen)\b/iu.test(text.trim())) { await button.focus(); await button.press("Enter"); return; }
  }
  throw new Error("the authorized document row has no Open action");
}
