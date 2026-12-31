import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import tailwind from "@tailwindcss/vite";
import { build,normalizePath,type Plugin } from "vite";
import { bimIfcPreviewReviewPinV1 } from "./bim-candidate-source-run.ts";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { browserLaunchOptionsV1,launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const [mode,...extra]=process.argv.slice(2);
assert.ok(!extra.length&&(mode==="--bundle-only"||mode==="--browser"),"Choose --bundle-only or --browser");
const root=process.cwd();
const ui=join(root,"🧰️framework/🔨️modules/🖱️ui/🧱️elements");
const entry=join(import.meta.dirname,"bim-ifc-preview-browser-page.tsx");
const partialUi:Plugin={
  name:"isolated-ifc-preview-ui-entry",
  enforce:"pre",
  resolveId(source,importer){
    if(source==="@semio-tech/ui-react"&&importer&&normalizePath(importer).endsWith("/🧭️open-with/🟦️.tsx"))return "\0ifc-preview-ui-entry";
  },
  load(id){
    if(id!=="\0ifc-preview-ui-entry")return;
    return 'export { UIDialog } from '+JSON.stringify(normalizePath(join(ui,"📨️UIDialog","🟦️.tsx")))+
      '; export { SharedBorderRow } from '+JSON.stringify(normalizePath(join(ui,"🪢️SharedBorderRow","🟦️.tsx")))+';';
  },
};

const reviewedBytes=await readFile(join(import.meta.dirname,"bim-ifc-header-preview-shared-layer-review.json"));
assert.equal(Bun.SHA256.hash(reviewedBytes,"hex"),bimIfcPreviewReviewPinV1);
const reviewed=JSON.parse(reviewedBytes.toString()).changes as {path:string;after:string}[];
const verifyInputs=async()=>{
  const inputs=reviewed.filter(row=>row.path.includes("📰️header-preview")||row.path.includes("🧭️open-with")||row.path.includes("📂️picked-file-opening"));
  assert.equal(inputs.length,5,"Expected exact reviewed dialog and header provider inputs");
  for(const row of inputs)assert.equal(Bun.SHA256.hash(await readFile(join(root,row.path)),"hex"),row.after,"Fixture source differs from review: "+row.path);
};
await verifyInputs();
const output=await build({
  configFile:false,
  root:join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"),
  publicDir:false,
  logLevel:"warn",
  plugins:[partialUi,tailwind()],
  resolve:{dedupe:["react","react-dom"]},
  esbuild:{jsx:"automatic"},
  build:{write:false,cssCodeSplit:false,rollupOptions:{input:entry,output:{inlineDynamicImports:true}}},
});
assert.ok(!Array.isArray(output)&&"output" in output,"Expected one fixture bundle");
await verifyInputs();
const chunks=output.output;
const main=chunks.find(item=>item.type==="chunk"&&item.isEntry);
const css=chunks.find(item=>item.type==="asset"&&item.fileName.endsWith(".css"));
assert.ok(main&&css,"Expected real dialog JavaScript and renderer stylesheet");
const assetPins=chunks.map(row=>({name:row.fileName,sha256:Bun.SHA256.hash(row.type==="chunk"?row.code:row.source,"hex")}))
  .sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);
const bundlePin=Bun.SHA256.hash(JSON.stringify(assetPins),"hex");
console.log(JSON.stringify({bundlePin,script:main.fileName,stylesheet:css.fileName,outputs:chunks.length,sourceReview:bimIfcPreviewReviewPinV1}));
if(mode==="--bundle-only")process.exit(0);

const files=new Map(chunks.map(row=>["/"+row.fileName,row]));
const html='<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>BIM IFC preview fixture</title>'+
  '<link rel="stylesheet" href="/'+css.fileName+'"><div class="semio-scope"><div id="app"></div><div id="portal"></div></div>'+
  '<script type="module" src="/'+main.fileName+'"></script>';
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(req){
  const path=decodeURIComponent(new URL(req.url).pathname);
  if(path==="/")return new Response(html,{headers:{"content-type":"text/html; charset=utf-8"}});
  const file=files.get(path);
  if(!file)return new Response("Not found",{status:404});
  const mime=file.type==="chunk"?"text/javascript":file.fileName.endsWith(".css")?"text/css":"application/octet-stream";
  const bytes=file.type==="chunk"?file.code:typeof file.source==="string"?file.source:new Uint8Array(file.source);
  return new Response(bytes,{headers:{"content-type":mime}});
}});
process.env.PLAYWRIGHT_BROWSERS_PATH=repoPlaywrightBrowsersPath(root);
try{
  const path=resolve(root,"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🧗️wall-depth/🧗️wall-depth.ifc");
  const buffer=await readFile(path);
  assert.equal(Bun.SHA256.hash(buffer,"hex"),"de6799dc91d9618672dcfddf3e6b005bf7bf39ad50f18b5f8123b562fd0de935");
  const browser=await launchBrowserV1(browserLaunchOptionsV1());
  try{
    for(const text of [
      {lang:"en",preview:"File preview",schema:"IFC schema",name:"Model name",software:"Originating software",cancel:"Cancel"},
      {lang:"de",preview:"Dateivorschau",schema:"IFC-Schema",name:"Modellname",software:"Erstellungssoftware",cancel:"Abbrechen"},
    ]){
      const page=await browser.newPage({viewport:{width:390,height:844},locale:text.lang});
      try{
        const errors:string[]=[];
        page.on("pageerror",error=>errors.push(error.message));
        await page.goto(new URL("/?lang="+text.lang,server.url).href);
        const picker=page.getByLabel("IFC",{exact:true});
        await picker.setInputFiles({name:"Attic.ifc",mimeType:"application/x-ifc",buffer});
        const dialog=page.getByRole("dialog"),preview=dialog.getByRole("region",{name:text.preview,exact:true});
        await preview.locator("dd").first().waitFor();
        assert.deepEqual(await preview.locator("dt,dd").allTextContents(),[text.schema,"IFC4",text.name,"Attic.ifc",text.software,"semio BIM"]);
        const radio=dialog.getByRole("radio",{name:"BIM",exact:true});
        for(let i=0;i<5&&!(await radio.evaluate(node=>document.activeElement===node));i++)await page.keyboard.press("Tab");
        assert.ok(await radio.evaluate(node=>document.activeElement===node),"The keyboard could not reach the BIM radio");
        await page.keyboard.press("Shift+Tab");
        const layout=await preview.evaluate(node=>{
          const style=getComputedStyle(node),list=node.querySelector("dl"),leaf=node.querySelector("dd");
          return {active:document.activeElement===node,focus:style.outlineStyle!=="none"&&parseFloat(style.outlineWidth)>0,
            display:list&&getComputedStyle(list).display,wrap:leaf&&getComputedStyle(leaf).overflowWrap,
            viewport:node.getBoundingClientRect().right<=innerWidth+1&&node.scrollWidth<=node.clientWidth+1};
        });
        assert.deepEqual(layout,{active:true,focus:true,display:"grid",wrap:"anywhere",viewport:true});
        const cancel=dialog.getByRole("button",{name:text.cancel,exact:true});
        for(let i=0;i<4&&!(await cancel.evaluate(node=>document.activeElement===node));i++)await page.keyboard.press("Tab");
        assert.ok(await cancel.evaluate(node=>document.activeElement===node),"Cancel was not reachable from the preview");
        await page.keyboard.press("Escape");
        await dialog.waitFor({state:"hidden"});
        assert.equal(await page.getByLabel("Outcome",{exact:true}).textContent(),"cancelled");
        const longName="Model_"+ "W".repeat(220);
        const longHeader="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('"+longName+"','',(''),(''),'','','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;ENDSEC;END-ISO-10303-21;";
        await picker.setInputFiles({name:"Long.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(longHeader)});
        const longValue=preview.locator("dd").filter({hasText:longName});
        await longValue.waitFor();
        const wrapping=await longValue.evaluate(node=>{
          const element=node as HTMLElement,range=document.createRange();range.selectNodeContents(element);
          return {lines:range.getClientRects().length,contained:element.scrollWidth<=element.clientWidth+1};
        });
        assert.ok(wrapping.contained&&wrapping.lines>1,"A long preview model name did not wrap into the narrow viewport");
        for(let i=0;i<5&&!(await radio.evaluate(node=>document.activeElement===node));i++)await page.keyboard.press("Tab");
        assert.ok(await radio.evaluate(node=>document.activeElement===node));
        await page.keyboard.press("Enter");
        await dialog.waitFor({state:"hidden"});
        assert.equal(await page.getByLabel("Outcome",{exact:true}).textContent(),"bim");
        assert.deepEqual(errors,[]);
        console.log(JSON.stringify({language:text.lang,model:"Attic.ifc",browser:browser.version(),layout,wrapping,decisions:["cancelled","bim"],bundlePin}));
      }finally{await page.close();}
    }
    await verifyInputs();
  }finally{await browser.close();}
}finally{await server.stop(true);}
