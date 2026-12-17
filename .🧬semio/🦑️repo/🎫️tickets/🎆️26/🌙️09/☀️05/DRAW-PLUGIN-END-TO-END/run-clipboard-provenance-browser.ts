/** 🌐️ Exercises the staged actual wire decoder in a headless browser without the app build. */
import {chromium} from "playwright";
import {applyPatch,parsePatch} from "diff";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
const overlay=new Map<string,string>();
for(const row of parsePatch(await Bun.file(new URL("clipboard-source-boundary.DRAFT.patch",import.meta.url)).text())) {
 const path=resolve(row.newFileName!.replace(/^b\//,""));const value=applyPatch(await Bun.file(path).text(),row);if(value===false)throw Error(`stale patch ${path}`);overlay.set(path,value);
}
const result=await Bun.build({entrypoints:[fileURLToPath(new URL("clipboard-provenance-browser-entry.ts",import.meta.url))],target:"browser",format:"esm",plugins:[{name:"overlay",setup(build){build.onLoad({filter:/\.ts$/},async args=>({contents:overlay.get(resolve(args.path))??await Bun.file(args.path).text(),loader:"ts"}));}}]});
if(!result.success)throw Error(result.logs.map(String).join("\n"));
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_EXECUTABLE ? {executablePath:process.env.CHROMIUM_EXECUTABLE} : {})});
try {
 const page=await browser.newPage();await page.addScriptTag({type:"module",content:await result.outputs[0]!.text()});await page.waitForFunction(() => typeof (globalThis as any).clipboardWire === "function");
 const value=await page.evaluate(()=>{
  const decode=(globalThis as any).clipboardWire;
  const origin={receiver:9,operation:42n,generation:7n,sequence:1,attempt:1};
  const result=decode({tag:"clipboard-raster-request",val:{req:17n,origin}});
  if(result.tag!=="clipboard-raster-request"||result.val.req!==17n||result.operationOrigin.operation!==42n||result.operationOrigin.generation!==7n)throw Error("exact request not preserved");
  for(const bad of [{req:0n,origin},{req:17n,origin:{...origin,attempt:0}},{req:17n,origin,extra:1},{req:17n}]){
   let refused=false;try{decode({tag:"clipboard-raster-request",val:bad});}catch{refused=true;}if(!refused)throw Error("malformed request accepted");
  }
  const generic=decode({tag:"invoke-extension",val:{req:17n,origin}});
  if(generic.tag!=="invoke-extension"||generic.operationOrigin!==undefined)throw Error("generic extension acquired provenance");
  return "passed exact and malformed browser transport decoding";
 });
 console.log(value);
} finally {await browser.close();}
