import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import { lstat, mkdtemp, mkdir, readFile, readdir, realpath, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { prepareUnicodePathFixtures } from "./ifc-zip-unicode-path-fixtures.mjs";

const ticket=dirname(fileURLToPath(import.meta.url)), checkout=resolve(process.env.IFC_POC_TEST_DIR ?? "/Users/ueli/Documents/ifc.semio-tech.com");
const expected=process.env.IFC_EXPECTED_MANIFEST_SHA256, firefox="/Applications/Firefox.app/Contents/MacOS/firefox";
const sha=bytes=>createHash("sha256").update(bytes).digest("hex"), pause=ms=>new Promise(resolve=>setTimeout(resolve,ms));
const plan=JSON.parse(await readFile(join(ticket,"ifc-wall-opening-edit-browser.json"),"utf8")), fixture=join(ticket,plan.fixture);
async function snapshot(){return readPinnedStandaloneIfcSite(checkout,expected);}
const files=await snapshot();
const original=await readFile(fixture), fixtureSha256=sha(original);
await stat(firefox);
if(process.argv.includes("--check")) {console.log(JSON.stringify({manifest:expected,assets:files.size,firefox,fixture,fixtureSha256,launched:false}));process.exit(0);}
const {WebSocket}=createRequire(import.meta.url)("ws");
const generated=join(ticket,"🗑️generated");await mkdir(generated,{recursive:true});
const run=await mkdtemp(join(generated,"ff-")),profile=join(run,"p"),downloads=join(run,"d"); await mkdir(profile);await mkdir(downloads);
const server=createServer((request,response)=>{const pathname=new URL(request.url,"http://localhost").pathname,name=pathname==="/"?"index.html":pathname.slice(1),bytes=files.get(name);if(!bytes){response.writeHead(404);response.end();return;}response.setHeader("Content-Type",name.endsWith(".js")?"text/javascript":name.endsWith(".html")?"text/html; charset=utf-8":"application/octet-stream");response.end(bytes);});
let child,socket,spawnError;const pending=new Map();const downloadEvents=[];let seq=0,logs="";
const command=(method,params={})=>new Promise((resolve,reject)=>{const id=++seq,timer=setTimeout(()=>{pending.delete(id);reject(Error("BiDi timeout: "+method));},15000);pending.set(id,{resolve,reject,timer,method});socket.send(JSON.stringify({id,method,params}));});
try {
  await new Promise((resolve,reject)=>{server.once("error",reject);server.listen(0,"127.0.0.1",resolve);});
  const origin="http://127.0.0.1:"+server.address().port;
  child=spawn(firefox,["--no-remote","--profile",profile,"--headless","--remote-debugging-port","0","about:blank"],{stdio:["ignore","pipe","pipe"]});
  child.once("error",error=>{spawnError=error;});
  child.stdout.on("data",chunk=>{logs+=chunk.toString();});child.stderr.on("data",chunk=>{logs+=chunk.toString();});
  let endpoint;
  for(let n=0;n<150;n++){const match=logs.match(/WebDriver BiDi listening on (ws:\/\/[^\s]+)/);if(match){endpoint=match[1].replace(/\/$/,"")+"/session";break;}if(spawnError)throw spawnError;if(child.exitCode!==null||child.signalCode!==null)throw Error("Firefox exited before BiDi endpoint: "+logs);await pause(100);}
  if(!endpoint)throw Error("Firefox did not announce BiDi endpoint: "+logs);
  socket=new WebSocket(endpoint);await new Promise((resolve,reject)=>{const timeout=setTimeout(()=>reject(Error("BiDi connection timeout")),10000);socket.once("open",()=>{clearTimeout(timeout);resolve();});socket.once("error",error=>{clearTimeout(timeout);reject(error);});});
  socket.on("message",bytes=>{const message=JSON.parse(bytes.toString());if(message.type==="event"&&["browsingContext.downloadWillBegin","browsingContext.downloadEnd"].includes(message.method))downloadEvents.push(message);
    if(!message.id)return;const p=pending.get(message.id);if(!p)return;pending.delete(message.id);clearTimeout(p.timer);if(message.type==="error")p.reject(Error(p.method+": "+message.error+" "+message.message));else p.resolve(message.result);});
  const session=await command("session.new",{capabilities:{alwaysMatch:{}}}), actualProfile=session.capabilities?.["moz:profile"];
  if(typeof actualProfile!=="string"||resolve(actualProfile)!==profile)throw Error("Cannot verify isolated Firefox profile from BiDi capabilities: "+JSON.stringify(actualProfile));
  await command("browser.setDownloadBehavior",{downloadBehavior:{type:"allowed",destinationFolder:downloads}});
  const tree=await command("browsingContext.getTree",{}),context=tree.contexts[0]?.context;assert.ok(context,"missing context");
  await command("session.subscribe",{events:["browsingContext.downloadWillBegin","browsingContext.downloadEnd"],contexts:[context]});
  await command("browsingContext.setViewport",{context,viewport:{width:1200,height:900}});
  await command("browsingContext.navigate",{context,url:origin,wait:"complete"});
  const evaluate=async expression=>{const result=await command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});if(result.type!=="success")throw Error("Page script failed: "+JSON.stringify(result));return result.result.value;};
  const until=async expression=>{for(let n=0;n<200;n++){if(await evaluate(expression))return;await pause(100);}throw Error("Timed out waiting for "+expression+"; status="+await evaluate('document.querySelector("#status")?.textContent'));};
  const set=(id,value)=>evaluate("(()=>{const e=document.getElementById("+JSON.stringify(id)+");if(!e)throw Error('missing');e.value="+JSON.stringify(value)+";e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));return true})()");
  const click=id=>evaluate("(()=>{const e=document.getElementById("+JSON.stringify(id)+");if(!e||e.disabled||!e.getClientRects().length)throw Error('unavailable');e.click();return true})()");
  await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');await set("language","en");
  await until('document.querySelector("#file")?.getClientRects().length > 0 && !document.querySelector("#loader-status")?.textContent && typeof document.querySelector("#file")?.onchange === "function"');
  assert.equal(sha(await readFile(fixture)),fixtureSha256);
  let localizedTrigger;
  if (process.argv.includes("--localized-trigger")) {
    const trigger = () => evaluate('JSON.stringify({name:document.querySelector("#filelabel").textContent,width:document.querySelector("#file").getBoundingClientRect().width,clip:getComputedStyle(document.querySelector("#file")).clipPath})').then(JSON.parse);
    const english = await trigger();
    assert.equal(english.name, "Open IFC file");
    assert.ok(english.width <= 1 && english.clip !== "none");
    await set("language", "de");
    await until('document.querySelector("#filelabel")?.textContent === "IFC-Datei öffnen"');
    assert.deepEqual(await trigger(), { ...english, name: "IFC-Datei öffnen" });
    await set("language", "en");
    await until('document.querySelector("#filelabel")?.textContent === "Open IFC file"');
    localizedTrigger = { english: english.name, german: "IFC-Datei öffnen" };
  }
  const located=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});assert.equal(located.nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:located.nodes[0].sharedId},files:[fixture]});
  await until('!!document.querySelector(\'#entity option[value="'+plan.opening+'"]\') && !document.querySelector("#entity").disabled');
  await set("entity",plan.opening);await set("view-direction","front");
  await until('!document.querySelector("#opening-authoring").hidden && document.querySelector("#opening-title").textContent.includes("Edit opening") && document.querySelector("#frame-controls").hidden');
  await click("opening-title");await until('!document.querySelector("#opening-fields").disabled && document.querySelector("#opening-apply").getClientRects().length>0');
  for(const [field,value] of Object.entries(plan.before))assert.equal(Number(await evaluate("document.getElementById("+JSON.stringify("opening-"+field)+").value")),value,field);
  async function completePaint() {
    await evaluate("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))");
    await until('document.querySelector("#frame-controls").hidden');
  }
  await completePaint();
  const raster=()=>evaluate('(()=>{const c=document.querySelector("#view"),a=c.getContext("2d").getImageData(0,0,c.width,c.height).data;let count=0;for(let i=3;i<a.length;i+=4)if(a[i])count++;return JSON.stringify({width:c.width,height:c.height,count,data:c.toDataURL()})})()');
  const before=JSON.parse(await raster());assert.ok(before.width>0&&before.height>0&&before.count>0,"empty viewport");
  for(const [field,value] of Object.entries(plan.after))await set("opening-"+field,String(value));await click("opening-apply");
  await until('!document.querySelector("#undo").disabled && document.querySelector("#frame-controls").hidden');
  await completePaint();
  const after=JSON.parse(await raster());assert.ok(after.count>0);assert.notEqual(after.data,before.data,"opening edit did not change viewport");
  await click("export");
  let ended;
  for(let attempt=0;attempt<150&&!ended;attempt++) {
    const began=downloadEvents.find(event=>event.method==="browsingContext.downloadWillBegin"&&event.params.context===context);
    if(began) ended=downloadEvents.find(event=>event.method==="browsingContext.downloadEnd"&&event.params.context===context&&event.params.download===began.params.download);
    if(!ended) await pause(100);
  }
  assert.equal(ended?.params.status,"complete","Firefox did not complete the correlated IFC download");
  const names=(await readdir(downloads)).filter(name=>name.endsWith(".ifc"));
  assert.equal(names.length,1);
  const resultPath=join(downloads,names[0]);
  if(ended.params.filepath) assert.equal(await realpath(ended.params.filepath),await realpath(resultPath));
  assert.ok((await lstat(resultPath)).isFile());
  assert.equal(dirname(await realpath(resultPath)),await realpath(downloads));
  const result=await readFile(resultPath);
  assert.equal(sha(await readFile(fixture)),fixtureSha256);
  const rows=bytes=>new Map([...bytes.toString().matchAll(/^#(\d+)=[^\n]+;$/gm)].map(([row,id])=>[id,row]));
  const old=rows(original),now=rows(result);assert.deepEqual([...now.keys()],[...old.keys()]);assert.deepEqual([...now].filter(([id,row])=>row!==old.get(id)).map(([id])=>id),plan.changedRecords);
  for(const id of [plan.host,plan.opening,plan.voidRelation])assert.equal(now.get(id),old.get(id));
  const [pointId, profileId] = plan.changedRecords;
  const point = now.get(pointId)?.match(/^#\d+=IFCCARTESIANPOINT\(\(([-+0-9.Ee]+),([-+0-9.Ee]+),([-+0-9.Ee]+)\)\);$/u);
  const profileRecord = now.get(profileId)?.match(/^#\d+=IFCRECTANGLEPROFILEDEF\(\.AREA\.,\$,#[0-9]+,([-+0-9.Ee]+),([-+0-9.Ee]+)\);$/u);
  assert.ok(point && profileRecord, "Firefox export must contain the STEP point and rectangular profile");
  assert.deepEqual(point.slice(1).map(Number), [plan.after.x, plan.after.y, plan.after.z]);
  assert.deepEqual(profileRecord.slice(1).map(Number), [plan.after.length, plan.after.thickness]);

  let slabEvidence;
  if(process.argv.includes("--slab-recess")) {
    const slabPlan=JSON.parse(await readFile(join(ticket,"ifc-slab-cut-browser.json"),"utf8"));
    await command("browsingContext.navigate",{context,url:origin,wait:"complete"});
    await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
    await set("language","en");
    await until('document.querySelector("#file")?.getClientRects().length > 0 && !document.querySelector("#loader-status")?.textContent && typeof document.querySelector("#file")?.onchange === "function"');
    await set("new-edition",slabPlan.edition);
    await until('!document.querySelector("#new-document").disabled');
    await click("new-document");
    await until('!document.querySelector("#wall-authoring").hidden && document.querySelector("#frame-controls").hidden');
    await click("wall-title");
    await set("prism-kind","slab");
    for(const [field,value] of Object.entries(slabPlan.slab)) await set("wall-"+field,String(value));
    await click("wall-create");
    await until('!!document.querySelector(\'#entity option[value="'+slabPlan.host+'"]\') && document.querySelector("#frame-controls").hidden');
    await set("entity",slabPlan.host);
    await until('!document.querySelector("#slab-cut-authoring").hidden');
    await click("slab-cut-title");
    await until('!document.querySelector("#slab-cut-fields").disabled && document.querySelector("#slab-cut-recess").getClientRects().length>0');
    for(const [field,value] of Object.entries(slabPlan.opening)) await set("slab-cut-"+field,String(value));
    assert.equal(await evaluate('document.querySelector("#slab-cut-recess-label").textContent'),"Top recess");
    await click("slab-cut-recess");
    assert.equal(await evaluate('document.querySelector("#slab-cut-recess").checked'),true);
    await until('!document.querySelector("#slab-cut-depth").disabled');
    await set("slab-cut-depth","0.1");
    const priorEntities=await evaluate('document.querySelector("#entity").options.length');
    await click("slab-cut-create");
    await until('document.querySelector("#entity").options.length > '+priorEntities+' && document.querySelector("#frame-controls").hidden');
    await completePaint();
    const slabCanvas=JSON.parse(await raster());assert.ok(slabCanvas.width>0&&slabCanvas.height>0&&slabCanvas.count>0,"empty recess viewport");
    const startEvent=downloadEvents.length, prior=new Set(await readdir(downloads));
    await click("export");
    let completed;
    for(let attempt=0;attempt<150&&!completed;attempt++){
      const began=downloadEvents.slice(startEvent).find(event=>event.method==="browsingContext.downloadWillBegin"&&event.params.context===context);
      if(began)completed=downloadEvents.slice(startEvent).find(event=>event.method==="browsingContext.downloadEnd"&&event.params.context===context&&event.params.download===began.params.download);
      if(!completed)await pause(100);
    }
    assert.equal(completed?.params.status,"complete","Firefox did not complete isolated recess download");
    const newNames=(await readdir(downloads)).filter(name=>name.endsWith(".ifc")&&!prior.has(name));
    assert.equal(newNames.length,1);
    const slabPath=join(downloads,newNames[0]);assert.ok((await lstat(slabPath)).isFile());
    assert.equal(dirname(await realpath(slabPath)),await realpath(downloads));
    if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(slabPath));
    const slabBytes=await readFile(slabPath), web=createRequire(import.meta.url)(join(generated,"web-ifc-proof/web-ifc-api-node.js")),api=new web.IfcAPI();
    await api.Init();
    const model=api.OpenModel(slabBytes);
    try {
      const relations=api.GetLineIDsWithType(model,web.IFCRELVOIDSELEMENT);
      assert.equal(relations.size(),1);
      const relation=api.GetLine(model,relations.get(0)),host=api.GetLine(model,relation.RelatingBuildingElement.value),opening=api.GetLine(model,relation.RelatedOpeningElement.value);
      assert.equal(host.expressID,Number(slabPlan.host));assert.equal(opening.PredefinedType.value,"RECESS");
      const placement=api.GetLine(model,opening.ObjectPlacement.value);assert.equal(placement.PlacementRelTo.value,host.ObjectPlacement.value);
      const axis=api.GetLine(model,placement.RelativePlacement.value),point=api.GetLine(model,axis.Location.value);
      const shape=api.GetLine(model,opening.Representation.value),body=api.GetLine(model,shape.Representations[0].value),solid=api.GetLine(model,body.Items[0].value);
      const bottom=point.Coordinates[2].value,cutterDepth=solid.Depth.value;
      assert.ok(Math.abs(bottom-0.1)<1e-9);assert.ok(Math.abs(cutterDepth-0.12)<1e-9);
      slabEvidence={host:host.expressID,opening:opening.expressID,relation:relations.get(0),recessDepth:slabPlan.slab.height-bottom,cutterDepth,canvas:slabCanvas.count,exportSha256:sha(slabBytes)};
    } finally {api.CloseModel(model);api.Dispose();}
  }

  let globalIdEvidence;
  if(process.argv.includes("--global-id") || process.argv.includes("--global-id-inspector")) {
    const vector=JSON.parse(await readFile(join(ticket,"ifc-global-id-search.json"),"utf8"));
    const records=vector.rows.map(row=>"#"+row.id+"="+row.type+"('"+row.guid+"',$,'"+row.name+"',$,$);").join("\n");
    const bytes=Buffer.from("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('search.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('IFC4X3_ADD2'));\nENDSEC;\nDATA;\n"+records+"\n#2000=IFCPERSON('0BBBBBBBBBBBBBBBBBBBBB',$,$,$,$,$,$,$);\nENDSEC;\nEND-ISO-10303-21;\n");
    const input=join(run,"global-id.ifc");await writeFile(input,bytes);
    await command("browsingContext.navigate",{context,url:origin,wait:"complete"});
    await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
    await set("language","en");
    await until('document.querySelector("#file")?.getClientRects().length > 0 && !document.querySelector("#loader-status")?.textContent && typeof document.querySelector("#file")?.onchange === "function"');
    const target=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
    assert.equal(target.nodes.length,1);await command("input.setFiles",{context,element:{sharedId:target.nodes[0].sharedId},files:[input]});
    await until('!!document.querySelector(\'#entity option[value="1002"]\')');
    await set("entity-search",vector.rows[0].guid);
    await until('document.querySelector("#search-result").textContent.includes("2 / 2")');
    assert.equal(await evaluate('!!document.querySelector(\'#entity option[value="1001"]\') && !!document.querySelector(\'#entity option[value="1004"]\')'),true);
    await set("entity-search",vector.rows[1].guid);
    await until('document.querySelector("#search-result").textContent.includes("1 / 1") && !!document.querySelector(\'#entity option[value="1002"]\')');
    await set("entity","1002");assert.equal(await evaluate('document.querySelector("#name").value'),"Beta");
    if(process.argv.includes("--global-id-inspector")) {
      assert.equal(await evaluate('document.querySelector("#global-id-value").value'),vector.rows[1].guid);
      assert.equal(await evaluate('document.querySelector("#global-id-value").readOnly'),true);
      await evaluate('Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async()=>{throw new Error("denied")}}});true');
      await click("global-id-copy");
      await until('document.querySelector("#global-id-status").textContent.includes("manual copying")');
      assert.equal(await evaluate('(()=>{const e=document.querySelector("#global-id-value");return document.activeElement===e && e.selectionStart===0 && e.selectionEnd===e.value.length})()'),true);
    }
    const startEvent=downloadEvents.length,prior=new Set(await readdir(downloads));await click("export");let completed;
    for(let n=0;n<150&&!completed;n++){
      const began=downloadEvents.slice(startEvent).find(event=>event.method==="browsingContext.downloadWillBegin"&&event.params.context===context);
      if(began)completed=downloadEvents.slice(startEvent).find(event=>event.method==="browsingContext.downloadEnd"&&event.params.context===context&&event.params.download===began.params.download);
      if(!completed)await pause(100);
    }
    assert.equal(completed?.params.status,"complete");
    const names=(await readdir(downloads)).filter(name=>name.endsWith(".ifc")&&!prior.has(name));assert.equal(names.length,1);
    const output=join(downloads,names[0]);assert.ok((await lstat(output)).isFile());assert.equal(dirname(await realpath(output)),await realpath(downloads));
    if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(output));
    const exported=await readFile(output);assert.deepEqual(exported,bytes);
    globalIdEvidence={selected:"1002",name:"Beta",duplicateMatches:2,exportSha256:sha(exported)};
  }

  async function checkZipName({ capture, oracleFile, caseId, expectedName, invalidId, expectedRefusal = "Could not open IFCZIP" }) {
    const oracle = JSON.parse(await readFile(join(capture, oracleFile), "utf8"));
    assert.match(oracle.sourceSha256, /^[a-f0-9]{64}$/);
    const vector = oracle.cases.find(row => row.id === caseId);
    assert.equal(vector?.archive, caseId + ".ifczip");
    assert.equal(vector.oracle.name, expectedName);
    assert.equal(vector.oracle.payloadSha256, oracle.sourceSha256);
    const archive = join(capture, vector.archive);
    const invalid = join(capture, invalidId + ".ifczip");
    const archiveSha256 = sha(await readFile(archive));
    if (vector.archiveSha256) assert.equal(archiveSha256, vector.archiveSha256);
    await command("browsingContext.navigate", { context, url: origin, wait: "complete" });
    await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
    await set("language", "en");
    await until('typeof document.querySelector("#file")?.onchange === "function"');
    const fileInput = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
    assert.equal(fileInput.nodes.length, 1);
    const selectFile = file => command("input.setFiles", { context, element: { sharedId: fileInput.nodes[0].sharedId }, files: [file] });
    await selectFile(archive);
    await until('document.querySelector("#document-filename")?.textContent?.includes(' + JSON.stringify(expectedName) + ') && !document.querySelector("#entity").disabled');
    const saveOriginal = async () => {
      const start = downloadEvents.length, prior = new Set(await readdir(downloads));
      await click("export");
      let began, completed;
      for (let n = 0; n < 150 && !completed; n++) {
        began = downloadEvents.slice(start).find(event => event.method === "browsingContext.downloadWillBegin" && event.params.context === context);
        if (began) completed = downloadEvents.slice(start).find(event => event.method === "browsingContext.downloadEnd" && event.params.context === context && event.params.download === began.params.download);
        if (!completed) await pause(100);
      }
      assert.equal(began?.params.suggestedFilename, expectedName);
      assert.equal(completed?.params.status, "complete");
      const created = (await readdir(downloads)).filter(name => !prior.has(name));
      assert.equal(created.length, 1);
      const output = join(downloads, created[0]);
      assert.ok((await lstat(output)).isFile());
      assert.equal(dirname(await realpath(output)), await realpath(downloads));
      if (completed.params.filepath) assert.equal(await realpath(completed.params.filepath), await realpath(output));
      const bytes = await readFile(output);
      assert.equal(sha(bytes), oracle.sourceSha256);
      await rm(output);
      return bytes;
    };
    const imported = await saveOriginal();
    await selectFile(invalid);
    await until('document.querySelector("#status")?.textContent?.startsWith(' + JSON.stringify(expectedRefusal) + ')');
    assert.ok((await evaluate('document.querySelector("#document-filename")?.textContent')).includes(expectedName));
    assert.deepEqual(await saveOriginal(), imported);
    assert.equal(sha(await readFile(archive)), archiveSha256);
    return { name: vector.oracle.name, sourceSha256: oracle.sourceSha256, archiveSha256 };
  }
  let zipFilenameEvidence;
  if (process.argv.includes("--zip-filename")) {
    const capture = resolve(process.env.IFC_CAPTURE_DIR ?? join(generated, "ifc-zip-filename"));
    zipFilenameEvidence = { ...await checkZipName({ capture, oracleFile: "oracle.json", caseId: "cp437-cafe", expectedName: "café.ifc", invalidId: "invalid-utf8" }), refusedInvalidUtf8: true };
  }
  let zipUnicodePathEvidence, zipBomEvidence;
  const checkUnicodePath = process.argv.includes("--zip-unicode-path");
  const checkLeadingBom = process.argv.includes("--zip-bom-identity");
  if (checkUnicodePath || checkLeadingBom) {
    const { directory: capture, close } = await prepareUnicodePathFixtures(process.env.IFC_UNICODE_PATH_CAPTURE_DIR);
    const scenario = { capture, oracleFile: "unicode-path-oracle.json", caseId: "central-ascii", expectedName: "élément.ifc" };
    try {
      if (checkUnicodePath) {
        zipUnicodePathEvidence = { ...await checkZipName({ ...scenario, invalidId: "conflicting-alternates" }), refusedConflictingAlternates: true };
      }
      if (checkLeadingBom) {
        const expectedRefusal = "Could not open IFCZIP · filename starts with U+FEFF";
        zipBomEvidence = { ...await checkZipName({ ...scenario, invalidId: "bom-conflicting-alternates", expectedRefusal }), expectedRefusal };
      }
    } finally { await close(); }
  }

  let columnEvidence;
  if(process.argv.includes("--column-section")) {
    const source=await realpath(process.env.IFC_COLUMN_SECTION_BEFORE_CAPTURE);
    const pin=process.env.IFC_COLUMN_SECTION_BEFORE_SHA256;
    assert.ok(source.startsWith(await realpath(generated)+"/"));
    const bytes=await readFile(source);
    assert.equal(sha(bytes),pin);
    const fixture=join(run,"section-column.ifc");
    await writeFile(fixture,bytes);

    await command("browsingContext.navigate",{context,url:origin,wait:"complete"});
    await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
    await set("language","en");
    await until('typeof document.querySelector("#file")?.onchange === "function"');
    const target=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
    assert.equal(target.nodes.length,1);
    await command("input.setFiles",{context,element:{sharedId:target.nodes[0].sharedId},files:[fixture]});
    await until('!!document.querySelector(\'#entity option[value="39"]\')');
    await set("entity","39");
    await click("inspect-geometry");
    await until('document.querySelector("#beam-section-fields")?.getClientRects().length > 0');
    const dimensions=async()=>JSON.parse(await evaluate('JSON.stringify(["extrusion-depth","beam-section-width","beam-section-height"].map(id=>document.getElementById(id).value))'));
    assert.deepEqual(await dimensions(),["4","0.4","0.6"]);
    await set("extrusion-depth","5");
    await set("beam-section-width","0.5");
    await set("beam-section-height","0.8");
    await set("language","de");
    assert.deepEqual(await dimensions(),["5","0.5","0.8"]);
    await click("extrusion-apply");

    const download=async()=>{
      await until('(()=>{const e=document.getElementById("export");return !!e&&!e.disabled&&e.getClientRects().length>0})()');
      const start=downloadEvents.length, prior=new Set(await readdir(downloads));
      await click("export");
      let completed;
      for(let n=0;n<150&&!completed;n++){
        const began=downloadEvents.slice(start).find(event=>event.method==="browsingContext.downloadWillBegin"&&event.params.context===context);
        if(began)completed=downloadEvents.slice(start).find(event=>event.method==="browsingContext.downloadEnd"&&event.params.context===context&&event.params.download===began.params.download);
        if(!completed)await pause(100);
      }
      assert.equal(completed?.params.status,"complete");
      const names=(await readdir(downloads)).filter(name=>name.endsWith(".ifc")&&!prior.has(name));
      assert.equal(names.length,1);
      const output=join(downloads,names[0]);
      assert.ok((await lstat(output)).isFile());
      assert.equal(dirname(await realpath(output)),await realpath(downloads));
      if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(output));
      return readFile(output);
    };
    const edited=await download();
    const previous=rows(bytes), next=rows(edited);
    assert.deepEqual([...previous.keys()],[...next.keys()]);
    const changed=[...next].filter(([id,value])=>previous.get(id)!==value);
    assert.equal(changed.length,2);
    assert.ok(changed.some(([,value])=>value.includes("IFCRECTANGLEPROFILEDEF(")));
    assert.ok(changed.some(([,value])=>value.includes("IFCEXTRUDEDAREASOLID(")));
    await until('!document.getElementById("undo").disabled');
    await click("undo");
    assert.deepEqual(await download(),bytes);
    await until('!document.getElementById("redo").disabled');
    await click("redo");
    assert.deepEqual(await download(),edited);
    assert.equal(sha(await readFile(source)),pin);
    columnEvidence={selected:"39",oldDimensions:[4,0.4,0.6],newDimensions:[5,0.5,0.8],changed:changed.map(([id])=>id),exportSha256:sha(edited)};
    if (process.argv.includes("--column-preview-guard")) {
      await set("beam-section-width", "1e-20");
      await click("extrusion-apply");
      await until('document.querySelector("#status")?.textContent === "Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden."');
      assert.deepEqual(await download(), edited);
      await until('!document.getElementById("undo").disabled');
      await click("undo");
      assert.deepEqual(await download(), bytes);
      await until('!document.getElementById("redo").disabled');
      await click("redo");
      assert.deepEqual(await download(), edited);
      columnEvidence.refusedCollapsedWidth = "1e-20";
    }
    const scenarios = [
      { flag: "--slab-dimensions", evidence: "slabDimensions", fixture: join(ticket, "ifc-prism-rotated-storey.ifc"),
        pin: process.env.IFC_SLAB_DIMENSIONS_BEFORE_SHA256, before: ["0.25", "4", "3"], after: ["0.4", "5", "2"] },
      { flag: "--wall-dimensions", evidence: "wallDimensions", fixture: join(ticket, "🗑️generated", "prototype-authored-first-wall.ifc"),
        pin: process.env.IFC_WALL_DIMENSIONS_BEFORE_SHA256, before: ["3", "4", "0.2"], after: ["4", "5", "0.3"] },
    ];
    for (const scenario of scenarios.filter(row => process.argv.includes(row.flag))) {
      const fixture = scenario.fixture;
      const input = await readFile(fixture);
      assert.equal(sha(input), scenario.pin);
      await set("language", "en");
      const target = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
      assert.equal(target.nodes.length, 1);
      await command("input.setFiles", { context, element: { sharedId: target.nodes[0].sharedId }, files: [fixture] });
      const name = JSON.stringify(fixture.slice(fixture.lastIndexOf("/") + 1));
      await until(`document.querySelector("#document-filename")?.textContent?.includes(${name}) && !document.querySelector("#entity").disabled`);
      await set("entity", "21");
      await click("inspect-geometry");
      await until('document.querySelector("#beam-section-fields")?.getClientRects().length > 0');
      assert.deepEqual(await dimensions(), scenario.before);
      const [depth, width, height] = scenario.after;
      await set("extrusion-depth", depth);
      await set("beam-section-width", width);
      await set("beam-section-height", height);
      await click("extrusion-apply");
      const output = await download();
      const originalRows = rows(input), modifiedRows = rows(output);
      assert.deepEqual([...modifiedRows.keys()], [...originalRows.keys()]);
      assert.deepEqual([...modifiedRows].filter(([id, row]) => row !== originalRows.get(id)).map(([id]) => id), ["17", "18"]);
      assert.deepEqual(await dimensions(), scenario.after);
      await until('!document.getElementById("undo").disabled');
      await click("undo");
      assert.deepEqual(await download(), input);
      await until('!document.getElementById("redo").disabled');
      await click("redo");
      assert.deepEqual(await download(), output);
      columnEvidence[scenario.evidence] = { selected: "21", changed: ["17", "18"], exportSha256: sha(output) };
    }
  }

  let textAuthor;
  if (process.argv.includes("--text-author")) {
    const {checkTextAuthor}=await import("./ifc-firefox-text-author.mjs");
    textAuthor=await checkTextAuthor({context,command,evaluate,until,set,click,origin,downloadEvents,downloads,pause,run});
  }
  let headerProbe;
  let earlierLogical;
  if (process.argv.includes("--earlier-logical")) {
    const {checkEarlierLogical} = await import("./ifc-firefox-earlier-logical.mjs");
    earlierLogical = await checkEarlierLogical({context,command,evaluate,until,set,click,origin,downloadEvents,downloads,pause,run});
  }
  if (process.argv.includes("--header-probe")) {
    const { checkHeaderProbe } = await import("./ifc-firefox-header-probe.mjs");
    headerProbe = await checkHeaderProbe({ baseline: fixture, baselineBytes: original, baselineSha: fixtureSha256, context, command, evaluate, until, set, click, origin, downloadEvents, downloads, pause });
  }
  let previewPng;
  if (process.argv.includes("--preview-png")) {
    await until('!document.querySelector("#download-preview")?.disabled');
    const capture=JSON.parse(await raster());
    const offset=downloadEvents.length;
    await click("download-preview");
    let completed;
    for(let attempt=0;attempt<150&&!completed;attempt++){
      const events=downloadEvents.slice(offset);
      const began=events.find(event=>event.method==="browsingContext.downloadWillBegin"&&event.params.context===context);
      if(began)completed=events.find(event=>event.method==="browsingContext.downloadEnd"&&event.params.context===context&&event.params.download===began.params.download);
      if(!completed)await pause(100);
    }
    assert.equal(completed?.params.status,"complete","Firefox PNG download completion");
    const names=(await readdir(downloads)).filter(name=>name.endsWith(".png"));
    assert.equal(names.length,1);
    const path=join(downloads,names[0]);
    assert.ok((await lstat(path)).isFile());
    assert.equal(dirname(await realpath(path)),await realpath(downloads));
    if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(path));
    const {PNG}=createRequire(import.meta.url)("pngjs");
    const bytes=await readFile(path),actual=PNG.sync.read(bytes),expectedRaster=PNG.sync.read(Buffer.from(capture.data.split(",")[1],"base64"));
    assert.deepEqual([actual.width,actual.height],[capture.width,capture.height]);
    assert.deepEqual(actual.data,expectedRaster.data);
    previewPng={file:names[0],width:actual.width,height:actual.height,sha256:sha(bytes),canvasSha256:sha(actual.data)};
  }
  const followup=async(flag,runCase)=>{
    if(!process.argv.includes(flag)) return undefined;
    await command("browsingContext.navigate",{context,url:origin,wait:"complete"});
    await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
    await set("language","en");
    await until('typeof document.querySelector("#file")?.onchange === "function"');
    return runCase({context,command,evaluate,until,set,click,downloadEvents,downloads,pause,run});
  };
  const linearSignal=await followup("--linear-signal",async controls=>(await import("./ifc-firefox-linear-signal.mjs")).checkLinearSignal(controls));
  const materialDirect=await followup("--material-direct",async controls=>(await import("./ifc-firefox-material-direct.mjs")).checkMaterialDirect(controls));
  const refineKeyboard=await followup("--refine-keyboard",async controls=>(await import("./ifc-firefox-refine-keyboard.mjs")).checkRefineKeyboard(controls));
  const roundCreate=await followup("--round-create",async controls=>(await import("./ifc-firefox-round-create.mjs")).checkRoundCreate(controls));
  const earlierQuantity=await followup("--earlier-quantity",async controls=>(await import("./ifc-firefox-earlier-quantity.mjs")).checkEarlierQuantity(controls));
  const earlierReal=await followup("--earlier-real",async controls=>(await import("./ifc-firefox-earlier-quantity.mjs")).checkEarlierReal(controls));
  const earlierUnits=await followup("--earlier-units",async controls=>(await import("./ifc-firefox-earlier-quantity.mjs")).checkEarlierUnits(controls));
  const selectedDirectrix=await followup("--selected-directrix",async controls=>(await import("./ifc-firefox-selected-directrix.mjs")).checkSelectedDirectrix(controls));
  const indexedDisk=await followup("--indexed-disk",async controls=>(await import("./ifc-firefox-indexed-disk.mjs")).checkIndexedDisk(controls));
  const roadSeam=await followup("--road-seam",async controls=>(await import("./ifc-firefox-road-seam.mjs")).checkRoadSeam(controls));
  const gridAxes=await followup("--grid-axes",async controls=>(await import("./ifc-firefox-grid-axes.mjs")).checkGridAxes(controls));
  const multipleForks=await followup("--multiple-forks",async controls=>(await import("./ifc-firefox-multiple-forks.mjs")).checkMultipleForks(controls));
  const identifierFork=await followup("--identifier-fork",async controls=>(await import("./ifc-firefox-identifier-fork.mjs")).checkIdentifierFork(controls));
  const typeSearch=await followup("--type-search",async controls=>(await import("./ifc-firefox-type-search.mjs")).checkTypeSearch(controls));
  const navigationPaging=await followup("--navigation-paging",async controls=>(await import("./ifc-firefox-navigation-paging.mjs")).checkNavigationPaging(controls));
  const propertyPaging=await followup("--property-paging",async controls=>(await import("./ifc-firefox-property-paging.mjs")).checkPropertyPaging(controls));
  const ifc4x3LocalDecimal=await followup("--ifc4x3-local-decimal",async controls=>(await import("./ifc-firefox-local-decimal.mjs")).checkIfc4x3LocalDecimal(controls));
  const wellnessProfile=await followup("--wellness-profile",async controls=>(await import("./ifc-firefox-wellness-profile.mjs")).checkWellnessProfile(controls));
  const earlierCountEdit=await followup("--earlier-count-edit",async controls=>(await import("./ifc-firefox-count-edit.mjs")).checkEarlierCountEdit(controls));
  const earlierPositiveEdit=await followup("--earlier-positive-edit",async controls=>(await import("./ifc-firefox-positive-edit.mjs")).checkEarlierPositiveEdit(controls));
  const earlierPositiveMeasure=await followup("--earlier-positive-measure",async controls=>(await import("./ifc-firefox-earlier-quantity.mjs")).checkEarlierPositiveMeasure(controls));
  const earlierDecimals=await followup("--earlier-decimals",async controls=>(await import("./ifc-firefox-earlier-quantity.mjs")).checkEarlierDecimals(controls));
  const earlierRealEdit=await followup("--earlier-real-edit",async controls=>(await import("./ifc-firefox-real-edit.mjs")).checkEarlierRealEdit(controls));
  const modalHistory=await followup("--modal-history",async controls=>(await import("./ifc-firefox-modal-history.mjs")).checkModalHistory(controls));
  await snapshot();
  console.log(JSON.stringify({modalHistory,earlierRealEdit,selectedDirectrix,indexedDisk,roadSeam,wellnessProfile,gridAxes,multipleForks,identifierFork,typeSearch,navigationPaging,propertyPaging,ifc4x3LocalDecimal,earlierCountEdit,earlierPositiveEdit,earlierPositiveMeasure,earlierDecimals,earlierUnits,earlierReal,earlierQuantity,roundCreate,refineKeyboard,materialDirect,linearSignal,textAuthor,earlierLogical,previewPng,headerProbe,zipFilename:zipFilenameEvidence,zipUnicodePath:zipUnicodePathEvidence,zipBom:zipBomEvidence,column:columnEvidence,globalId:globalIdEvidence,slabRecess:slabEvidence,localizedTrigger,manifest:expected,browser:session.capabilities.browserVersion,profileVerified:true,fixtureSha256,opening:plan.opening,changed:plan.changedRecords,canvasBefore:before.count,canvasAfter:after.count,exportSha256:sha(result)}));
} finally {
  if(socket?.readyState===WebSocket.OPEN){try{await command("session.end",{});}catch{}socket.close();}
  if(child && child.exitCode===null && child.signalCode===null && !spawnError){child.kill("SIGTERM");await Promise.race([new Promise(resolve=>child.once("exit",resolve)),pause(5000)]);if(child.exitCode===null && child.signalCode===null){child.kill("SIGKILL");await Promise.race([new Promise(resolve=>child.once("exit",resolve)),pause(5000)]);}}
  await new Promise(resolve=>server.close(resolve));
  if(child && !spawnError && child.exitCode===null && child.signalCode===null) throw Error("Firefox process "+child.pid+" did not exit; isolated profile retained at "+run);
  await rm(run,{recursive:true,force:true});
}
