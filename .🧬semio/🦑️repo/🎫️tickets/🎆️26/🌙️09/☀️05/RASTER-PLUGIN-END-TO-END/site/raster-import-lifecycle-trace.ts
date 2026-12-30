import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import type { BrowserContext } from "playwright";

const file = "chunk-Ce_p1Is-.js";
const hash = "b07618435adc5257d4635aeefc0492354f464262fc4d80707074262f6a2d555d";
const tag = "[RASTER-IMPORT-LIFECYCLE]";

const hooks = [
  ['J=()=>{U.abort(),q()}', 'J=()=>{rasterImportLog(F,"preview-abort",L()),U.abort(),q()}'],
  ['xe=[],Ce=E===null?', 'xe=[],route=rasterImportLog(F,"route",E===null?"plugin":"direct",$.aborted),Ce=E===null?'],
  ['const b=y4(m.output);if(b!==void 0&&u===void 0)', 'const b=y4(m.output);rasterImportLog(o,"command-output",s,b!==void 0,i(),a.aborted);if(b!==void 0&&u===void 0)'],
  ['()=>t.onActionRef.current(y,r.source??void 0,!1,void 0,r)', '()=>{rasterImportLog(o,"cancel-dispatch",String(b.operation),String(b.generationValue),i());return t.onActionRef.current(y,r.source??void 0,!1,void 0,r).then(value=>(rasterImportLog(o,"cancel-reply",value.kind),value))}'],
  ['const l=()=>{i||r?.cancel()},c=()=>{i||(i=!0,t.signal?.removeEventListener("abort",l)', 'const l=()=>{rasterImportLog(t.title,"task-abort",i,r!==void 0,t.current()),i||r?.cancel()},c=()=>{rasterImportLog(t.title,"task-finish",String(e),i),i||(i=!0,t.signal?.removeEventListener("abort",l)'],
  ['const v=await e.awaitOperationSettle(n,r.instanceId,h.id,s);if(v!==null||s.aborted||!i()||y>=Nbr)return v', 'const v=await e.awaitOperationSettle(n,r.instanceId,h.id,s);if(v!==null||s.aborted||!i()||y>=Nbr){rasterImportLog(o,"landing-result",String(h.id),s.aborted,i(),v===null?"no-result":v.fault?.fault?.code??"applied");return v}'],
] as const;

/** 🔍️ Adds bounded diagnostics to one identified private fixture response. */
export function instrumentRasterImportLifecycleV1(body: Buffer): string {
  assert.equal(createHash("sha256").update(body).digest("hex"), hash);
  let code = body.toString("utf8");
  for (const [needle, insertion] of hooks) {
    const at = code.indexOf(needle);
    assert.ok(at >= 0 && code.indexOf(needle, at + needle.length) < 0, "Import trace anchor must match once");
    code = code.slice(0, at) + insertion + code.slice(at + needle.length);
  }
  return `let rasterImportSamples=0;function rasterImportLog(title,event,...values){if((title==="cancelled.jpg"||title==="lands.jpg")&&!(event==="command-output"&&!values[1]&&!values[3])&&!(event==="task-finish"&&values[0]==="undefined")&&rasterImportSamples++<40)console.log(${JSON.stringify(tag)},JSON.stringify([Math.round(performance.now()),title,event,...values]));}
${code}`;
}

/** 🪝️ Serves the instrumented response without changing the saved proof. */
export async function installRasterImportLifecycleTraceV1(context: BrowserContext): Promise<void> {
  await context.route(`**/assets/${file}`, async (route) => {
    const response = await route.fetch();
    const headers = { ...response.headers() };
    delete headers["content-length"];
    delete headers.etag;
    await route.fulfill({ response, headers, body: instrumentRasterImportLifecycleV1(await response.body()) });
  }, { times: 1 });
}
