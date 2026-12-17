import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
function once(anchor:string,replacement:string) {
  assert.equal(source.split(anchor).length,2,"Workflow anchor drift");
  source=source.replace(anchor,replacement);
}
const diagnostics='async function recordBrowserDiagnostics(page: Page) {';
once(diagnostics,`
const importPhaseEvents: Array<{line:string;receivedAt:number}> = [];
async function recordBrowserDiagnostics(page: Page) {
  await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1"));
  page.on("console", message => {
    const line=message.text();
    const prefix="[TRACE] raster-png-import ";
    const at=line.indexOf(prefix);
    if(at>=0) importPhaseEvents.push({line:line.slice(at),receivedAt:performance.now()});
  });
`);
const oracle='  console.log("[STAGE] independent PNG pixel oracle passed");';
once(oracle,oracle+`
  assert.equal(new URL(page.url()).origin,"http://127.0.0.1:6197","Diagnostic preview origin mismatch");
  assert(importPhaseEvents.length>0,"No native phase trace reached page console; diagnostics or stderr delivery is unconfirmed");
  const parsed=importPhaseEvents.map(row=>{
    const match=/^\\[TRACE\\] raster-png-import operation=(\\S+) generation=(\\S+) phase=(base64|png|candidate|publication|handoff)$/.exec(row.line);
    assert(match,"Unexpected or incomplete native phase trace: "+row.line);
    return {operation:match[1],generation:match[2],phase:match[3],receivedAt:row.receivedAt};
  });
  assert.equal(new Set(parsed.map(row=>JSON.stringify([row.operation,row.generation]))).size,1,"More than one numeric operation stream; actor identity unconfirmed");
  assert.deepEqual(parsed.map(row=>row.phase),["base64","png","candidate","publication","handoff"],"Native phase sequence incomplete");
  console.log("[PNG NATIVE PHASES UNBOUND]",JSON.stringify({origin:new URL(page.url()).origin,events:parsed,clock:"host console delivery, not native transition time",identity:"numeric operation/generation only; actor and instance not established"}));
  await browser.close();
  await rm(downloadsPath,{recursive:true,force:true});
  process.exit(0);
`);
new Bun.Transpiler({loader:"ts"}).transformSync(source);
if(process.argv.includes("--check")) {
  console.log("Native phase observer workflow anchors and syntax verified; no runtime delivery proved");
  process.exit(0);
}
assert.equal(new URL(process.argv[2]??"http://invalid").origin,"http://127.0.0.1:6197","Provide exact diagnostic preview");
await plugin({name:"png-import-native-phase-observer",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
