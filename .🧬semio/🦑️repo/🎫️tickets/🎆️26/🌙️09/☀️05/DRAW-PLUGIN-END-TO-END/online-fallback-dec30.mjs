import assert from "node:assert/strict";
import { validateReleasePinV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔒️release-pin.mjs";

/** 🧾️ Selects the unique attested first-start main core of the exact production release. */
export function selectOnlineCoreV1(manifest,origin,version){
 const pin=validateReleasePinV1(manifest,{version});assert(Array.isArray(manifest.files),"Release files required");
 const matches=manifest.files.filter(file=>typeof file?.path==="string"&&/(?:^|\/)semio_hub_draw_component\.core(?:-[a-f0-9]{16})?\.wasm\.gz\.bin$/u.test(file.path));
 assert.equal(matches.length,1,"Expected one startup core");const file=matches[0];
 assert(file.start===true&&Number.isSafeInteger(file.bytes)&&file.bytes>0&&/^[a-f0-9]{64}$/u.test(file.sha256)&&file.path.split("/").every(part=>part&&part!=="."&&part!==".."),"Invalid startup core");
 const url=new URL(file.path.split("/").map(encodeURIComponent).join("/"),origin).href;return {pin,file,url};
}

/** ⛔️ Holds only the first matching request until the probe has tapped Open online. */
export function stalledFirstRequestV1(url){
 const expected=new URL(url);let count=0,enter,release;const entered=new Promise(resolve=>{enter=resolve;}),held=new Promise(resolve=>{release=resolve;});
 return {entered,release:()=>release(),count:()=>count,async handle(route){
  const actual=new URL(route.request().url());
  if(actual.origin!==expected.origin||actual.pathname!==expected.pathname||(count===0&&actual.href!==expected.href))return route.continue();
  count++;if(count!==1)return route.continue();enter();await held;await route.abort("aborted").catch(()=>undefined);
 }};
}

/** 🔍️ Reads and admits the exact candidate before any browser is started. */
export async function readOnlineCandidateV1(origin,version,fetcher=fetch){
 const url=new URL("semio-release.json",origin).href;
 try {const response=await fetcher(url,{redirect:"error",cache:"no-store",signal:AbortSignal.timeout(15000)});assert(response.ok,`HTTP ${response.status}`);return selectOnlineCoreV1(await response.json(),origin,version);}
 catch(error){throw new Error(`[preflight] release manifest ${url}: ${error.message}`,{cause:error});}
}

/** 🔏️ Binds the page-observed startup file and entry to preflight evidence. */
export function verifyObservedOnlineCandidateV1(manifest,origin,expected){
 const actual=selectOnlineCoreV1(manifest,origin,expected.pin.version);
 assert.equal(actual.pin.entry,expected.pin.entry,"Boot entry changed");
 assert.deepEqual([actual.file.path,actual.file.bytes,actual.file.sha256,actual.file.start],[expected.file.path,expected.file.bytes,expected.file.sha256,expected.file.start],"Boot startup core changed");
 return actual;
}
