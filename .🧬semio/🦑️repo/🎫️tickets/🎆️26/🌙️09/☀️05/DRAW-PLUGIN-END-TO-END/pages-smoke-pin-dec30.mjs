import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { validatePreviewBaselinePinV1, validateReleasePinV1, verifyDrawReleaseEntryV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔒️release-pin.mjs";

function pagesPinValidator(origin, pin) {
 if (!pin.previewUpgradeBaseline) return validateReleasePinV1;
 const url = new URL(origin);
 assert(url.protocol === "http:" && url.hostname === "127.0.0.1", "preview upgrade baseline requires a loopback origin");
 assert(/^[a-f0-9]{64}$/u.test(pin.manifestSha256 ?? ""), "preview upgrade baseline requires a trusted manifest digest");
 return validatePreviewBaselinePinV1;
}

/** 🧾️ Validates the pinned release or explicitly trusted local upgrade baseline before launch. */
export async function preflightPagesPinV1(origin,version,fetcher=fetch,options={}){
 const url=new URL("semio-release.json",origin).href;
 try {
  const validate=pagesPinValidator(origin,options);
  const response=await fetcher(url,{redirect:"error",cache:"no-store",signal:AbortSignal.timeout(15000)});
  assert(response.ok,`HTTP ${response.status}`);
  if(options.manifestSha256===undefined)return validate(await response.json(),{version});
  assert(/^[a-f0-9]{64}$/u.test(options.manifestSha256),"trusted manifest digest must be a lowercase SHA-256");
  const bytes=Buffer.from(await response.arrayBuffer());
  assert.equal(createHash("sha256").update(bytes).digest("hex"),options.manifestSha256,"manifest digest changed");
  return {
   ...validate(JSON.parse(bytes.toString("utf8")),{version}),
   manifestSha256:options.manifestSha256,
   ...(options.previewUpgradeBaseline ? { previewUpgradeBaseline: true } : {}),
  };
 }catch(error){throw new Error(`[preflight] release manifest ${url}: ${error.message}`,{cause:error});}
}

/** 🔏️ Requires the browser's own boot response to match the admitted release and entry. */
export async function verifyPagesBootPinV1(response,origin,pin,phase){
 const url=new URL("semio-release.json",origin).href;
 try {
  const validate=pagesPinValidator(origin,pin);
  if (!response.ok()) throw Error(`HTTP ${response.status()}`);
  assert.equal(response.request().redirectedFrom(),null,"redirect refused");
  let manifest;
  if(pin.manifestSha256===undefined)manifest=await response.json();
  else {
   const bytes=await response.body();
   assert.equal(createHash("sha256").update(bytes).digest("hex"),pin.manifestSha256,"manifest digest changed");
   manifest=JSON.parse(bytes.toString("utf8"));
  }
  validate(manifest,pin);
  return manifest;
 }catch(error){throw new Error(`[${phase}] release manifest ${url}: ${error.message}`,{cause:error});}
}

export { verifyDrawReleaseEntryV1 as verifyPagesEntryV1 };

/** 🧭️ Pins both the manifest and executable entry observed during browser navigation. */
export async function navigatePagesReleaseV1(page, origin, pin, phase) {
 const manifestUrl = new URL("semio-release.json", origin).href;
 const entryUrl = new URL(pin.entry, origin).href;
 try {
  const [manifestResponse, entryResponse, navigation] = await Promise.all([
   page.waitForResponse(response => response.url() === manifestUrl, { timeout: 90000 }),
   page.waitForResponse(response => response.url() === entryUrl, { timeout: 90000 }),
   page.goto(origin, { waitUntil: "domcontentloaded", timeout: 90000 }),
  ]);
  const manifest = await verifyPagesBootPinV1(manifestResponse, origin, pin, phase);
  await verifyPagesEntryV1(entryResponse, origin, manifest);
  return { navigation, manifest };
 } catch (error) {
  throw new Error(`[${phase}] release launch at ${origin}: ${error.message}`, { cause: error });
 }
}
