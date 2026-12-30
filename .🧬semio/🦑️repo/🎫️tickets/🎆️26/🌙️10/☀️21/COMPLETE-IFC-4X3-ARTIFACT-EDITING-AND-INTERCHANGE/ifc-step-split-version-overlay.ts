/** 🔐 Bind all page worker requests to the HTML-authenticated split version. */
import assert from "node:assert/strict";
export function splitEditionSource(input:string):string {
 const marker="declare const IFC_WORKER_VERSION: string;";
 const helper=`function ifcWorkerUrl():URL {
  const version=typeof document==="undefined"?undefined:document.documentElement.dataset.ifcWorkerVersion;
  if(!version||!/^[a-f0-9]{16}$/u.test(version))throw new IfcWorkerUnavailableError("IFC worker version is unavailable");
  const url=new URL("./edition-worker.js",import.meta.url);
  url.searchParams.set("v",version);
  return url;
}`;
 assert.equal(input.split(marker).length,2);input=input.replace(marker,helper);
 const spaced='const url = new URL("./edition-worker.js", import.meta.url);\n    if (typeof IFC_WORKER_VERSION === "string") url.searchParams.set("v", IFC_WORKER_VERSION);';
 assert.equal(input.split(spaced).length,2);input=input.replace(spaced,"const url = ifcWorkerUrl();");
 const compact='const url=new URL("./edition-worker.js",import.meta.url);\n if(typeof IFC_WORKER_VERSION==="string")url.searchParams.set("v",IFC_WORKER_VERSION);';
 assert.equal(input.split(compact).length,3);input=input.replaceAll(compact,"const url=ifcWorkerUrl();");
 assert.ok(!input.includes("IFC_WORKER_VERSION"));
 return input;
}
