import type {Browser} from "playwright";
import {join} from "node:path";
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";
const python=process.env.PDF_ACCEPTANCE_PYTHON?[process.env.PDF_ACCEPTANCE_PYTHON,"-I"]:["repo","tools","exec","--light","uv","--","run","--no-project","--with","pymupdf==1.26.7","--with","pypdf[crypto]","--with","pillow==13.0.0","python","-I"];
async function run(browser:Browser,locale:"en"|"de",kind:"visible"|"offpage"){
 const pane=await session(browser,locale==="en"?"en-US":"de-DE","jpeg-png-"+locale+"-"+kind),e:any={phase:"fixture",error:"",locale,kind,downloads:[],quietMs:3000};
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,join(import.meta.dir,"jpeg-png-oracle.py"),...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 try{
  const suffix=kind==="offpage"?"-offpage":"",source=join(out,locale+"-jpeg-png-source.pdf");e.fixture=call("fixture"+suffix,source);if(!(await pane.open(source,180000)).notice.startsWith("shell.documentTransfer.file-opened|"))throw Error("open not confirmed");
  e.phase="export";await pane.showTab("pdf.object");const button=await uiControl(pane.page,"pdf-export-png");const label=locale==="en"?"Export this page as PNG at 150 ppi":"Diese Seite als PNG mit 150 ppi exportieren";if(!(await button.textContent()??"").includes(label))throw Error("incorrect PNG action");
  const capture=(download:any)=>e.downloads.push(download.suggestedFilename());pane.page.on("download",capture);
  try{const [download]=await Promise.all([pane.page.waitForEvent("download",{timeout:120000}),button.click()]);e.filename=download.suggestedFilename();if(e.filename!=="page-1.png")throw Error("incorrect PNG filename");const png=join(out,locale+"-jpeg-png.png");await download.saveAs(png);e.png=call("png"+suffix,source,png);await pane.page.waitForTimeout(e.quietMs);e.unsupportedNotices=(await pane.notices()).filter((x:string)=>x.startsWith("stdio.pdf.png-export-image-unsupported|"));if(e.downloads.length!==1||e.unsupportedNotices.length)throw Error("partial download or unsupported-image refusal observed")}finally{pane.page.off("download",capture)}
  e.phase="save";const saved=await pane.save(locale+"-jpeg-png-saved.pdf",180000);e.saved=call("saved"+suffix,source,saved.path);e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+(kind==="offpage"?": off-page DCT JPEG to PNG":": DCT JPEG to PNG"),pass:e.phase==="complete",evidence:e});try{consoleVerdict(locale+(kind==="offpage"?" off-page JPEG PNG":" JPEG PNG"),pane)}finally{await pane.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en","visible"),de:b=>run(b,"de","visible"),"en-offpage":b=>run(b,"en","offpage"),"de-offpage":b=>run(b,"de","offpage")});
