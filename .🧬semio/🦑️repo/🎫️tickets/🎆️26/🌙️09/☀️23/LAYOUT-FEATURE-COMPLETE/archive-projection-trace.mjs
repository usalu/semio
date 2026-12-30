import assert from "node:assert/strict";
export async function installArchiveProjectionTrace(page) {
  await page.route(/renderer-B8_sSoG8\.js$/, async route => {
    const response = await route.fetch();
    const source = await response.text();
    const needle = '()=>Fe.refreshUi(he.instanceId,rt));if(S.current.markCovered';
    assert.equal(source.split(needle).length, 2);
    const trace = '()=>Fe.refreshUi(he.instanceId,rt));console.log("ARCHIVE_PANEL_TRACE "+JSON.stringify({instance:he.instanceId,panels:(rt.panels??[]).map(x=>[x.key,x.bodyKey]),replies:(nt.panels??[]).map(x=>{const s=JSON.stringify(x.value??null);return {key:x.key,saved:s.includes("LAYOUT-EDIT-731"),diverged:s.includes("LAYOUT-ORIGINAL-ONLY-731"),span15:s.includes("content.span.0.15"),span24:s.includes("content.span.0.24")}})}));if(S.current.markCovered';
    const invoke = 'const c={instanceId:e,actionId:String(l),invocationKind:r},d=Ha.open("invoke",c);';
    assert.equal(source.split(invoke).length, 2);
    const observe = 'console.log("ARCHIVE_INVOKE "+JSON.stringify({instance:e,action:l,args:s?.arguments},(_,v)=>typeof v==="bigint"?String(v):v).slice(0,2000));';
    const operation = 'return n.read||(n.original=n.operations[e],n.read=!0),n.original}acceptInput';
    assert.equal(source.split(operation).length, 2);
    const raw = 'n.read||(n.original=n.operations[e],n.read=!0);if(n.value.surface.includes("framework.panel.inspection")){const raw=JSON.stringify(n.original,(_,v)=>typeof v==="bigint"?String(v):ArrayBuffer.isView(v)?new TextDecoder().decode(v):Array.isArray(v)&&v.length>2&&v.every(x=>Number.isInteger(x)&&x>=0&&x<256)?new TextDecoder().decode(Uint8Array.from(v)):v);if(e===0)console.log("ARCHIVE_PATCH_HEADER "+JSON.stringify({surface:n.value.surface,revision:n.value.revision,operationCount:n.value.operationCount,shape:raw?.slice(0,320)}));if(raw?.includes("LAYOUT-")||raw?.includes("content.span.0."))console.log("ARCHIVE_RAW_PATCH "+JSON.stringify({surface:n.value.surface,revision:n.value.revision,operation:e,saved:raw.includes("LAYOUT-EDIT-731"),diverged:raw.includes("LAYOUT-ORIGINAL-ONLY-731"),span15:raw.includes("content.span.0.15"),span24:raw.includes("content.span.0.24")}));}return n.original}acceptInput';
    await route.fulfill({ response, body: source.replace(needle, trace).replace(invoke, observe + invoke).replace(operation, raw) });
  });
}
