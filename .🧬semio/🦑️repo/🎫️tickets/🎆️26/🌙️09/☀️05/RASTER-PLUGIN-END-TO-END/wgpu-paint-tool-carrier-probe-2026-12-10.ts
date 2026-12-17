import { fileURLToPath } from "node:url";

const path = fileURLToPath(new URL("./wgpu-headed-editable-smoke-2026-12-09.ts", import.meta.url));
const original = await Bun.file(path).text();
const insertion = ' await page.addInitScript(()=>';
const start = "try{\n const page=await setup();";
const end = "\n}catch(e){const shot=await activePage";
for (const anchor of [insertion, start, end]) {
  if (original.split(anchor).length !== 2) throw Error("Unexpected editable smoke anchor: " + anchor);
}

const instrumentation = String.raw`
 page.on("console", message => {
  if (message.text().startsWith("TOOL_CARRIER") || /\[TRACE\] wgpu-shell dispatch action=(setActiveTool|interactionSelect)/.test(message.text())) {
   console.log(message.text());
  }
 });
 await page.context().route(url => decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"), async route => {
  const response = await route.fetch();
  const worker = await response.text();
  const anchor = "const projected = await route.project(surfaceId);";
  if (worker.split(anchor).length !== 2) throw Error("Unexpected frame-worker render projection");
  const observation = ' try { if(surfaceId==="raster-composite"||surfaceId==="raster-navigator") console.log("TOOL_CARRIER",JSON.stringify({surfaceId,viewState,revision:projected?.document?.revision,patches:current.uiPatches.length,scene:(projected?.document?.nodes??[]).map(node=>({key:node.key,component:node.component?.tag??node.component?.kind,args:Object.keys(node.component?.val??{})}))})); } catch(error) { console.log("TOOL_CARRIER_ERROR",String(error)); }';
  await route.fulfill({ response, body: worker.replace(anchor, anchor + observation) });
 });
`;

const witness = String.raw`try{
 const page=await setup();
 await until(page, state => state.composite?.id === "semio-demo" && state.navigator?.id === "semio-demo", "Demo unavailable");
 const box=await area(page, "raster-composite");
 const x=box.x+box.width*0.45,y=box.y+box.height*0.5;
 await page.mouse.click(x,y);
 const selected=await until(page,state=>state.chrome.actions.some((action:any)=>action.action==="interactionSelect"&&String(action.args).includes("backdrop")),"Composite did not dispatch Backdrop selection",15000);
 console.log("PROBE_SELECTED",JSON.stringify(selected.chrome.actions.slice(-5)));
 await activateBrush(page);
 await page.waitForTimeout(3000);
 await page.mouse.move(x,y);
 await page.mouse.down();
 await page.mouse.move(x+55,y+12,{steps:10});
 await page.mouse.up();
 await page.waitForTimeout(5000);
 const state=await observe(page);
 console.log("PROBE_AFTER_STROKE",JSON.stringify({composite:state.composite,navigator:state.navigator,actions:state.chrome.actions,parked:state.chrome.parked,faults}));
`;

const contents = original.slice(0, original.indexOf(start)).replace(insertion, instrumentation + insertion)
  + witness + original.slice(original.indexOf(end));
new Bun.Transpiler({ loader: "ts" }).transformSync(contents);
if (process.argv[2] !== "--validate") {
  Bun.plugin({
    name: "Raster WGPU tool carrier probe",
    setup(builder) {
      builder.onLoad({ filter: /wgpu-headed-editable-smoke-2026-12-09\.ts$/ }, args =>
        args.path === path ? { contents, loader: "ts" } : undefined);
    },
  });
  await import(path);
}
