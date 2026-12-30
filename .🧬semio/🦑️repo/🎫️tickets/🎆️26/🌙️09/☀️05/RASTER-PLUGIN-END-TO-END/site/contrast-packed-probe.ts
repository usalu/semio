import type { Page } from "playwright";

/** 🔬️ Observes one packed candidate in memory without modifying its files. */
export async function installContrastPackedProbe(page: Page): Promise<void> {
  await page.route("**/assets/chunk-J2bBXaA4.js", async route => {
    const response = await route.fetch();
    let body = await response.text();
    const gesture = 'o=>Nf(t,e,"change",o)?.then(()=>{})';
    const sync = 'if(K.current!==h.documentSyncJson)try{$e.syncDocumentJson(h.documentSyncJson),K.current=h.documentSyncJson}';
    const retired = 'i.lane.abort("retired")';
    if (body.split(gesture).length !== 2 || body.split(sync).length !== 2 || body.split(retired).length !== 2) throw new Error("contrast probe anchors differ");
    body = body.replace(gesture, 'o=>(window.__contrastTransportTrace?.phase&&console.warn("[CONTRAST-LANE]",JSON.stringify({key:e.key,input:o,scope:i.slice(0,120)})),Nf(t,e,"change",o))?.then(()=>{})');
    body = body.replace(retired, '(window.__contrastTransportTrace?.phase&&console.warn("[CONTRAST-RETIRE]"),i.lane.abort("retired"))');
    body = body.replace(sync, 'if(K.current!==h.documentSyncJson)try{window.__contrastTransportTrace?.phase&&console.warn("[CONTRAST-SCENE]",JSON.stringify(JSON.parse(h.documentSyncJson).layers?.filter(x=>x.kind==="adjustment").map(x=>({id:x.id,params:x.params})))),$e.syncDocumentJson(h.documentSyncJson),K.current=h.documentSyncJson}');
    await route.fulfill({ response, body });
  });
}
