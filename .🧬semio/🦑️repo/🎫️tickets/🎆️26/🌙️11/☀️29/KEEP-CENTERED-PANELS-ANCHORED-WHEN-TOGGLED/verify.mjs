import {chromium} from "playwright";
import {build} from "esbuild";
import {compile} from "@tailwindcss/node";
import {readFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import path from "node:path";
import assert from "node:assert/strict";
const dir=path.dirname(fileURLToPath(import.meta.url));
const bundle=await build({entryPoints:[path.join(dir,"demo.tsx")],bundle:true,write:false,jsx:"automatic",define:{"process.env.NODE_ENV":'"production"'},loader:{".svg":"text",".wasm":"empty",".css":"empty",".wgsl":"text"}});
const cssFile="🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css";
const compiler=await compile(await readFile(cssFile,"utf8"),{base:path.resolve(path.dirname(cssFile)),onDependency(){}});
const browser=await chromium.launch(process.env.CHROME_CHANNEL ? {channel:process.env.CHROME_CHANNEL}: {});
try {
for(const {anchor,hostWidth,panelWidth,maximumMidpointDrift} of JSON.parse(await readFile(path.join(dir,"center.cases.json"),"utf8"))){
 const page=await browser.newPage({viewport:{width:1200,height:800}});
 page.on("pageerror",err=>console.error(err.message));
 await page.goto("about:blank#"+anchor+"/"+panelWidth);
 await page.setContent(`<main style="position:relative;width:${hostWidth}px;height:600px;margin:auto"></main>`);
 await page.addScriptTag({content:bundle.outputFiles[0].text});
 const search=anchor==="window-search";
 const overlay=page.locator(search ? '[data-slot="window-search-overlay"]' : '[data-slot="panel"]');
 const tab=search ? overlay.locator('[data-slot="window-pane-chrome-toggle"]') : page.locator('[data-slot="panel-tab-button"]').first();
 await tab.waitFor({state:"attached",timeout:10000});
 async function style(){const classes=await page.locator("[class]").evaluateAll(nodes=>nodes.flatMap(n=>Array.from(n.classList)));await page.addStyleTag({content:compiler.build(classes)});}
 await style();
 async function midpoint(){const b=await tab.boundingBox();assert(b);return b.x+b.width/2;}
 const foldedBox=await tab.boundingBox();const folded=await midpoint();await tab.click();await overlay.locator(search ? '[data-slot="search-input"]' : '[data-slot="panel-content"]').waitFor();await style();const open=await midpoint();
 const panel=await overlay.boundingBox();assert(panel);assert(Math.abs(panel.x+panel.width/2-folded)<maximumMidpointDrift);assert(panel.width>foldedBox.width);assert(Math.abs((foldedBox.x-panel.x)-(panel.x+panel.width-foldedBox.x-foldedBox.width))<2*maximumMidpointDrift);
 await tab.click();await overlay.locator(search ? '[data-slot="search-input"]' : '[data-slot="panel-content"]').waitFor({state:'detached'});const closed=await midpoint();
 console.log(anchor,{folded,open,closed});assert(Math.abs(folded-open)<maximumMidpointDrift);assert(Math.abs(folded-closed)<maximumMidpointDrift);await page.close();
}
}finally{await browser.close();}
