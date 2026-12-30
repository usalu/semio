import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";
async function run(browser:Browser,locale:"en"|"de"){
 const pane=await session(browser,locale==="en"?"en-US":"de-DE","text-order-"+locale),e:any={phase:"fixture",error:"",locale};
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,join(import.meta.dir,"text-order-oracle.py"),...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 try{
  const source=join(out,locale+"-text-order-source.pdf");e.fixture=call("fixture",source);const opened=await pane.open(source,180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error("open not confirmed");
  e.phase="all";await pane.showTab("pdf.object");const action=await uiControl(pane.page,"pdf-export-text");const name=locale==="en"?"Export the document as text":"Dokument als Text exportieren";if(!(await action.textContent()??"").includes(name))throw Error("missing localized text action");
  const [whole]=await Promise.all([pane.page.waitForEvent("download",{timeout:120000}),action.click()]);e.allName=whole.suggestedFilename();if(e.allName!=="document.txt")throw Error("wrong full download name");const wholePath=join(out,locale+"-text-order-all.txt");await whole.saveAs(wholePath);e.all=call("all",wholePath);
  e.phase="selected";const [picked]=await Promise.all([pane.page.waitForEvent("download",{timeout:120000}),pane.act("export-document",{object:"text",extra:"3,2,1,3"})]);e.selectedName=picked.suggestedFilename();if(e.selectedName!=="document.txt")throw Error("wrong selected download name");const pickedPath=join(out,locale+"-text-order-selected.txt");await picked.saveAs(pickedPath);e.selected=call("selected",pickedPath);
  e.phase="save";const saved=await pane.save(locale+"-text-order-saved.pdf",180000);e.saved=call("saved",source,saved.path);e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+": text export page order",pass:e.phase==="complete",evidence:e});try{consoleVerdict(locale+" text page order",pane)}finally{await pane.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
