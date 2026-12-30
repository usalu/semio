import assert from "node:assert/strict";
export async function witness(page) {
  await page.route(/chunk-Cw8cHiAz\.js$/, async route => {
    const response = await route.fetch();
    let source = await response.text();
    const restore = "return j&&await MY.restore(w.plugin,w.session.instanceId,m),j";
    const action = "const Ut=Ne.documentLoadGateRef.current;let ui;";
    const pack = "await f.loadWindowConfigPack(h,x),w.push(x)";
    for (const needle of [restore,action,pack]) assert.equal(source.split(needle).length,2);
    source = source.replace(restore,'if(j){const id=w.session.pluginId+"#"+w.session.instanceId;(globalThis.__keptWitness??=new Set()).add(id);console.log("KEPT_RESTORE_START",id);try{await MY.restore(w.plugin,w.session.instanceId,m)}finally{globalThis.__keptWitness.delete(id);console.log("KEPT_RESTORE_END",id)}}return j');
    if (process.env.SEMIO_KEEP_CAMERA_WITNESS.includes("settle")) source = source.replace("try{await MY.restore", "try{await O.refresh();console.log(\"KEPT_SURFACE_SETTLED\",id);await MY.restore");
    source = source.replace(pack,'console.log("KEPT_PACK_START",x.window_id,x.window_kind_id),await f.loadWindowConfigPack(h,x),console.log("KEPT_PACK_END",x.window_id),w.push(x)');
    const trace = 'if(globalThis.__keptWitness?.has(ut.pluginId+"#"+ut.instanceId)){console.log("KEPT_INPUT",_e.provenance.origin,ht,In);if(_e.provenance.origin==="tick"&&ht==="setCamera")return ' + (process.env.SEMIO_KEEP_CAMERA_WITNESS==="suppress" ? "tt();" : "void 0;") + '}';
    const observed = trace.replace("return void 0;", "void 0;");
    if (process.env.SEMIO_KEEP_CAMERA_WITNESS.includes("suppress")) {
      const match = /if\(fi==="drop"\)return ([A-Za-z_$][\w$]*)\(\);/.exec(source.slice(source.indexOf(action),source.indexOf(action)+1400));
      assert.ok(match);
      source = source.replace(action, trace.replace("return tt();", "return "+match[1]+"();") + action);
    } else source = source.replace(action, observed + action);
    await route.fulfill({response,body:source});
  });
}
