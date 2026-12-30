import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {fixture,out,runSteps,session,uiControl,consoleVerdict,verdicts} from "./journey-kit.ts";
import {panel,rowIndex} from "./sweep-attachments-draft.ts";

const folder=join(out,"compressed-attachment-fixtures");
const made=Bun.spawnSync([...python,join(import.meta.dir,"import-attachment-pair.py"),folder],{stdout:"pipe",stderr:"pipe"});
if(made.exitCode!==0)throw Error(made.stderr.toString());
function verify(...args:string[]) {
 const result=Bun.spawnSync([...python,join(import.meta.dir,"compressed-attachment-proof.py"),...args],{stdout:"pipe",stderr:"pipe",timeout:30_000});
 if(result.exitCode!==0)throw Error((result.stdout.toString()+result.stderr.toString()).slice(-1800));
 return JSON.parse(result.stdout.toString());
}
const manager='[data-slot="panel-tab-button"][id="os.task-manager"]:visible';
const cancel='[data-semio-task-manager-cancel^="documentTransfer:"], [id^="os.task-manager.cancel.documentTransfer:"]';
async function run(browser:Browser,language:"en"|"de",mode:"small"|"large"|"cancel") {
 const pane=await session(browser,language==="de"?"de-DE":"en-US",mode+"-"+language);
 const evidence:any={mode,phase:"start",progress:[],checkpoints:[],error:"",fixtureOracle:made.stdout.toString()};
 const clock=performance.now();const mark=(name:string)=>evidence.checkpoints.push({name,atMs:performance.now()-clock});
 try {
  const initial=await pane.open(fixture);if(!initial.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(initial.notice);
  const before=await pane.pageRows();
  await pane.page.evaluate(()=>{const w=window as any;w.__pdfImportSamples=[];const started=performance.now();const sample=()=>{if(w.__pdfImportSamples.length>=200)return;const text=[...document.querySelectorAll('[role="progressbar"], [data-semio-task-manager-window], [id="os.task-manager.panel"]')].filter(n=>n.getClientRects().length).map(n=>(n.textContent??"").trim().slice(0,500));if(text.length&&w.__pdfImportSamples.length<200)w.__pdfImportSamples.push({atMs:performance.now()-started,text})};w.__pdfImportObserver=new MutationObserver(sample);w.__pdfImportObserver.observe(document.body,{subtree:true,childList:true,characterData:true,attributes:true});sample()});
  const path=join(folder,(mode==="small"?"small":"large")+".pdf");
  if(mode!=="cancel"){
   evidence.phase="open";mark("open-requested");const opened=await pane.open(path);mark("open-notice");evidence.notice=opened.notice;if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(opened.notice);evidence.pages=await pane.pageRows();if(!evidence.pages.some((s:string)=>s.endsWith("/ 1")))throw Error("expected one page");
   evidence.phase="download";const body=await panel(pane,language);await body.getByText("sample.bin",{exact:false}).first().waitFor({state:"visible",timeout:30_000});mark("attachment-visible");
   const row=await rowIndex(pane,"sample.bin"),button=await uiControl(pane.page,"pdf-attachment-"+row+"-download");
   const [download]=await Promise.all([pane.page.waitForEvent("download",{timeout:90_000}),button.click()]);
   mark("download-event");if(download.suggestedFilename()!=="sample.bin")throw Error("attachment filename mismatch");
   const destination=join(out,language+"-compressed-"+mode+".bin");await download.saveAs(destination);mark("download-saved");
   evidence.download=verify("download",path,destination,mode);
   evidence.phase="save";const saved=await pane.save(language+"-compressed-"+mode+"-saved.pdf",180_000);evidence.saved=verify("inspect",path,saved.path,mode);mark("save-verified");evidence.phase="complete"
  }
  else {evidence.phase="cancel";mark("picker-requested");const [picker]=await Promise.all([pane.page.waitForEvent("filechooser"),pane.press("openArtifactFile")]);mark("picker-ready");await picker.setFiles(path);mark("file-selected");const tab=pane.page.locator(manager).first();await tab.click();const control=pane.page.locator(cancel).filter({visible:true}).first();await control.waitFor({state:"visible"});mark("cancel-visible");await control.click();mark("cancel-click-completed");evidence.notice=await pane.noticeWithCode("shell.documentTransfer.open-cancelled",/./u);mark("cancel-notice");if(!evidence.notice)throw Error("missing cancellation notice");evidence.pages=await pane.pageRows();if(JSON.stringify(before)!==JSON.stringify(evidence.pages))throw Error("previous page rows changed");mark("prior-rows-verified");evidence.phase="prior-save";const previous=await pane.save(language+"-compressed-cancel-previous.pdf",180_000);evidence.previous=verify("previous",fixture,previous.path);mark("prior-save-verified");evidence.phase="complete"}
 } catch(error){evidence.error=String(error).slice(0,1000)} finally {evidence.progress=await pane.page.evaluate(()=>{const w=window as any;w.__pdfImportObserver?.disconnect();return w.__pdfImportSamples??[]}).catch(()=>[]);verdicts.push({step:language+": compressed attachment "+mode,pass:evidence.phase==="complete",evidence});try { consoleVerdict(language+" compressed attachment "+mode,pane); } finally { await pane.close(); }}
}
const handlers:Record<string,(browser:Browser)=>Promise<void>>={};for(const language of ["en","de"] as const)for(const mode of ["small","large","cancel"] as const)handlers[language+"-"+mode]=browser=>run(browser,language,mode);
await runSteps(Object.keys(handlers),handlers);
