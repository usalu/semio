import { instrumentViewerTransfer, instrumentViewerCli, instrumentViewerEnvironment } from "./wgpu-viewer-transfer-trace-2026-12-10";
import { fileURLToPath } from "node:url";
const workflow = fileURLToPath(new URL("./wgpu-headed-editable-smoke-2026-12-09.ts", import.meta.url));
const program = await Bun.file(workflow).text();
const start = "try{\n const page=await setup();", end = "\n}catch(e){const shot=await activePage";
if (program.split(start).length !== 2 || program.split(end).length !== 2) throw Error("Unexpected headed smoke boundaries");
const body = String.raw`
function sceneId(state: any, kind: string): string | undefined {
 const hit = state.chrome.hits.find((h: any) => h.kind === "ComponentScene" && (h.windowId === kind || h.windowId?.endsWith("::" + kind)) && Array.isArray(h.rect));
 return hit?.windowId;
}
function saturatedBuckets(png: PNG): Set<string> {
 const values = new Set<string>();
 for (let i=0;i<png.data.length;i+=16) {
  const r=png.data[i]!,g=png.data[i+1]!,b=png.data[i+2]!;
  if (png.data[i+3]===255 && Math.max(r,g,b)-Math.min(r,g,b)>35 && Math.max(r,g,b)>60) values.add([r,g,b].map(x=>Math.floor(x/16)).join(":"));
 }
 return values;
}
try {
 const page=await setup();
 const switchTimeout=Number(process.env.RASTER_WGPU_VIEWER_SWITCH_TIMEOUT_MS??120000);
 assert(Number.isSafeInteger(switchTimeout) && switchTimeout>0,"Invalid Viewer switch timeout");
 if (process.env.RASTER_WGPU_VIEWER_DIRECT === "1") {
  const view=await until(page,s=>sceneId(s,"framework.window.image") && sceneId(s,"raster-view-navigator"),"Direct Viewer Image and Navigator scenes unavailable",35000);
  console.log("RASTER_VIEWER_DIRECT_PASS",JSON.stringify({imageId:sceneId(view,"framework.window.image"),navigatorId:sceneId(view,"raster-view-navigator")}));
 } else {
 let editor=await until(page,s=>s.composite?.id==="semio-demo" && s.navigator?.id==="semio-demo" && !!layer(s.composite,"backdrop")?.imageKey && sceneId(s,"raster-composite") && sceneId(s,"raster-navigator"),"Editor demo scenes unavailable",120000);
 const edited=process.env.RASTER_WGPU_VIEWER_EDITED === "1";
 if (edited) {
  const before=layer(editor.composite,"backdrop").imageKey;
  const composite=await area(page,sceneId(editor,"raster-composite")!);
  await page.bringToFront();
  const x=composite.x+composite.width*0.45,y=composite.y+composite.height*0.5;
  const previous=(await observe(page)).chrome.actions.at(-1)?.seq??0;
  await page.mouse.click(x,y);
  await until(page,state=>state.chrome.actions.some((action:any)=>action.seq>previous&&action.action==="interactionSelect"&&String(action.args).includes("backdrop")),"Composite did not select Backdrop",15000);
  await activateBrush(page);
  await page.mouse.move(x,y);
  await page.mouse.down();
  await page.mouse.move(x+Math.min(80,composite.width*0.08),y+12,{steps:12});
  await page.mouse.up();
  await page.mouse.move(1,1);
  editor=await until(page,state=>{
   const composite=layer(state.composite,"backdrop")?.imageKey,navigator=layer(state.navigator,"backdrop")?.imageKey;
   return composite && composite===navigator && composite!==before;
  },"Edited source image did not reach both Editor panes");
  console.log("RASTER_VIEWER_EDIT",JSON.stringify({before,after:layer(editor.composite,"backdrop").imageKey,atMs:Math.round(performance.now())}));
 }
 const sourceId=layer(editor.composite,"backdrop").imageKey;
 const editorImage=saturatedBuckets((await pixels(page,await area(page,sceneId(editor,"raster-composite")!))).png);
 const editorNavigator=saturatedBuckets((await pixels(page,await area(page,sceneId(editor,"raster-navigator")!))).png);
 assert(editorImage.size>=2 && editorNavigator.size>=2,"Editor demo does not provide a colored image witness");
 const viewerStarted=performance.now();
 console.log("RASTER_ROLE_CLICK",JSON.stringify({role:"viewer",sourceId,atMs:Math.round(viewerStarted)}));
 await physical(page,n=>n.key==="playground.navbar.roles.viewer","Switch to Raster viewer");
  const viewer=await until(page,s=>sceneId(s,"framework.window.image") && sceneId(s,"raster-view-navigator") && layer(s.viewerImage,"backdrop")?.imageKey===sourceId && layer(s.viewerNavigator,"backdrop")?.imageKey===sourceId,"Viewer Image and Navigator did not present the source document",switchTimeout);
 const viewerMilliseconds=Math.round(performance.now()-viewerStarted);
 const imageId=sceneId(viewer,"framework.window.image")!, navigatorId=sceneId(viewer,"raster-view-navigator")!;
 const image=saturatedBuckets((await pixels(page,await area(page,imageId))).png);
 const navigator=saturatedBuckets((await pixels(page,await area(page,navigatorId))).png);
 const common=(a:Set<string>,b:Set<string>)=>[...a].filter(color=>b.has(color));
 const imageShared=common(editorImage,image), navigatorShared=common(editorNavigator,navigator);
  console.log("RASTER_VIEWER_WITNESS",JSON.stringify({sourceId,imageId,navigatorId,viewerMilliseconds,imageSourceId:layer(viewer.viewerImage,"backdrop")?.imageKey,navigatorSourceId:layer(viewer.viewerNavigator,"backdrop")?.imageKey,editorImageColors:editorImage.size,editorNavigatorColors:editorNavigator.size,imageColors:image.size,navigatorColors:navigator.size,imageShared,navigatorShared,viewerHits:viewer.chrome.hits.filter((h:any)=>h.windowId===imageId||h.windowId===navigatorId),actions:viewer.chrome.actions.slice(-12)}));
 assert(image.size>=2 && imageShared.length>=2,"Viewer Image does not visibly share the editor demo palette");
 assert(navigator.size>=2 && navigatorShared.length>=2,"Viewer Navigator does not visibly share the editor demo palette");
 assert.deepEqual(faults,[]);
 if (edited) {
  const editorStarted=performance.now();
  console.log("RASTER_ROLE_CLICK",JSON.stringify({role:"editor",sourceId,atMs:Math.round(editorStarted)}));
  await physical(page,n=>n.key==="playground.navbar.roles.editor","Switch to Raster editor");
   const returned=await until(page,state=>sceneId(state,"raster-composite") && sceneId(state,"raster-navigator") && layer(state.composite,"backdrop")?.imageKey===sourceId && layer(state.navigator,"backdrop")?.imageKey===sourceId,"Round-trip did not preserve the edited image",switchTimeout);
  const editorMilliseconds=Math.round(performance.now()-editorStarted);
  const returnedImage=saturatedBuckets((await pixels(page,await area(page,sceneId(returned,"raster-composite")!))).png);
  const returnedNavigator=saturatedBuckets((await pixels(page,await area(page,sceneId(returned,"raster-navigator")!))).png);
  const editorImageShared=common(editorImage,returnedImage),editorNavigatorShared=common(editorNavigator,returnedNavigator);
  assert(editorImageShared.length>=2,"Returned Editor Composite does not visibly share the edited palette");
  assert(editorNavigatorShared.length>=2,"Returned Editor Navigator does not visibly share the edited palette");
  console.log("RASTER_VIEWER_EDITED_ROUNDTRIP",JSON.stringify({sourceId,viewerMilliseconds,editorMilliseconds,editorImageShared,editorNavigatorShared}));
 }
 console.log("RASTER_VIEWER_PASS",JSON.stringify({sourceId,imageId,navigatorId}));
 }
`;
const setup = program.slice(0,program.indexOf(start)).replace(' page.on("pageerror"',' page.on("console",m=>{const trace=m.text();if(trace.includes("[TRACE] shell session switch"))console.log("RASTER_VIEWER_SWITCH_TRACE",trace);if(trace.includes("chrome walk parked")||trace.includes("chrome close sample")||trace.includes("browser component close")||trace.includes("browser original frame failure")||trace.includes("browser original decoder failure")||trace.includes("ui-doc retained close refusal"))console.log("RASTER_VIEWER_CLOSE_TRACE",trace,"receivedMs="+Math.round(performance.now()));});\n page.on("pageerror"');
let contents=setup+body+program.slice(program.indexOf(end));
if (process.env.RASTER_WGPU_NATIVE_PACKET_TRACE === "1") {
 const active="activePage=page;";
 const prioritizeFrame = process.env.RASTER_WGPU_NATIVE_FRAME_FIRST === "1";
 const install=`${active}
 await page.context().route(url=>decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"),async route=>{
  const response=await route.fetch(),body=await response.text();
  const marker="function beginClose() {";
  const probe="function beginClose() {\\n if (pendingFault?.originalFailure?.bytes) console.log(\\"RASTER_NATIVE_PACKET\\", JSON.stringify(Array.from(pendingFault.originalFailure.bytes.slice(0,4096))));";
  if(body.split(marker).length!==2)throw Error("Viewer native packet trace needs exactly one close entry");
  let diagnosed=body.replace(marker,probe);
  if (${prioritizeFrame}) {
   const decoder="function runAssetDecodeTurn() {";
   if(diagnosed.split(decoder).length!==2)throw Error("Viewer native packet trace needs exactly one decoder step");
   const tracking="let rasterDiagnosticFrameUntil=0; for (const kind of [\\"debug\\",\\"log\\",\\"info\\"]) { const write=console[kind].bind(console); console[kind]=(...args)=>{if(String(args[0]).includes(\\"shell session switch\\")&&args.join(\\" \\").includes(\\"viewer\\"))rasterDiagnosticFrameUntil=performance.now()+4000;write(...args);}; }\\n";
   diagnosed=tracking+diagnosed.replace(decoder,decoder+"\\n if (performance.now()<rasterDiagnosticFrameUntil) return true;");
  }
  await route.fulfill({response,body:diagnosed});
 });
 page.on("console",message=>{if(message.text().startsWith("RASTER_NATIVE_PACKET "))console.log(message.text());});`;
 if(contents.split(active).length!==2)throw Error("Viewer native packet trace needs one page setup");
 contents=contents.replace(active,install);
}

if (process.env.RASTER_WGPU_VIEWER_TRANSFER_TRACE === "1") {
 const marker="activePage=page;";
 if(contents.split(marker).length!==2) throw Error("Viewer trace needs one setup site");
 const route=`${marker}
 await page.context().route(url=>decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"),async route=>{const response=await route.fetch();const body=instrumentViewerTransfer(await response.text(),process.env.RASTER_WGPU_VIEWER_QUEUE_TRACE === "1", !!process.env.RASTER_WGPU_VIEWER_ARCHIVE_CAPTURE);await route.fulfill({response,body});});
 const captures=new Map<string,Uint8Array>();
 page.on("console",m=>{const text=m.text(),prefix="RASTER_VIEWER_ARCHIVE_CHUNK ";if(!text.startsWith(prefix)||!process.env.RASTER_WGPU_VIEWER_ARCHIVE_CAPTURE)return;const [instance,offsetText,sizeText,encoded]=text.slice(prefix.length).split(" ");if(!instance||!encoded)return;const offset=Number(offsetText),size=Number(sizeText),chunk=Buffer.from(encoded,"base64");if(!Number.isSafeInteger(offset)||!Number.isSafeInteger(size)||offset<0||size<=0||size>16777216||offset+chunk.length>size)throw Error("Invalid diagnostic archive extent");const archive=captures.get(instance)??new Uint8Array(size);if(archive.length!==size)throw Error("Changed diagnostic archive extent");captures.set(instance,archive);archive.set(chunk,offset);if(offset+chunk.length===size){captures.delete(instance);void Bun.write(process.env.RASTER_WGPU_VIEWER_ARCHIVE_CAPTURE,archive).then(bytes=>console.log("RASTER_VIEWER_ARCHIVE_CAPTURED",bytes));}});
 page.on("console",m=>{const text=m.text(),prefix="RASTER_VIEWER_TRANSFER ";if(!text.startsWith(prefix))return;console.log(text);const event=JSON.parse(text.slice(prefix.length));if(event.name==="loadDocumentArchive"&&(event.phase==="refused"||event.phase==="finished"&&event.outcome==="fault"))faults.push(text);});`;
 contents=`import { instrumentViewerTransfer } from "./wgpu-viewer-transfer-trace-2026-12-10";\n`+contents.replace(marker,route);
 if(process.argv[2]==="--validate") { const path=process.argv[3]; if(!path) throw Error("Provide captured Worker bundle for trace validation"); const traced=instrumentViewerTransfer(await Bun.file(path).text(),process.env.RASTER_WGPU_VIEWER_QUEUE_TRACE === "1", !!process.env.RASTER_WGPU_VIEWER_ARCHIVE_CAPTURE); new Bun.Transpiler({loader:"js"}).transformSync(traced); console.log("RASTER_VIEWER_TRANSFER_VALIDATED"); }
}
if (process.env.RASTER_WGPU_GUEST_RECEIVING_TRACE === "1") {
 const marker="activePage=page;";
 if(contents.split(marker).length!==2) throw Error("Viewer guest trace needs one setup site");
 const route=`${marker}
 await page.context().route(url=>{const path=decodeURIComponent(url.pathname);return (path.endsWith("/cli.js")||path.endsWith("/environment.js")) && path.includes("preview2-shim");},async route=>{const response=await route.fetch(),path=decodeURIComponent(new URL(route.request().url()).pathname),kind=path.endsWith("/cli.js")?"cli":"environment";console.log("RASTER_GUEST_ROUTE",kind);const text=await response.text(),body=kind==="cli"?instrumentViewerCli(text):instrumentViewerEnvironment(text);await route.fulfill({response,body});});
 page.on("console",m=>{if(m.text().startsWith("RASTER_GUEST_RECEIVING "))console.log(m.text());});`;
 contents=`import { instrumentViewerCli, instrumentViewerEnvironment } from "./wgpu-viewer-transfer-trace-2026-12-10";\n`+contents.replace(marker,route);
 if(process.argv[2]==="--validate") { const path=process.env.RASTER_WGPU_VIEWER_TRANSFER_TRACE === "1"?process.argv[4]:process.argv[3]; if(!path)throw Error("Provide captured CLI shim for guest trace validation"); const traced=instrumentViewerCli(await Bun.file(path).text());new Bun.Transpiler({loader:"js"}).transformSync(traced);console.log("RASTER_GUEST_CLI_VALIDATED"); const envPath=process.env.RASTER_WGPU_VIEWER_TRANSFER_TRACE === "1"?process.argv[5]:process.argv[4];if(!envPath)throw Error("Provide captured environment shim");new Bun.Transpiler({loader:"js"}).transformSync(instrumentViewerEnvironment(await Bun.file(envPath).text()));console.log("RASTER_GUEST_ENV_VALIDATED"); }
}
new Bun.Transpiler({loader:"ts"}).transformSync(contents);
if(process.argv[2]==="--validate") console.log("Raster viewer smoke transpiles; no browser launched.");
else { Bun.plugin({name:"Raster viewer smoke",setup(builder){builder.onLoad({filter:/wgpu-headed-editable-smoke-2026-12-09\.ts$/},args=>args.path===workflow?{contents,loader:"ts"}:undefined);}}); await import(workflow); }
