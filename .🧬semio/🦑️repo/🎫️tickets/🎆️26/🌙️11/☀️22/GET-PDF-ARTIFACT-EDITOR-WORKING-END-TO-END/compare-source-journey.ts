import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {windowPanel} from "./sweep-attachments-draft.ts";
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";

async function run(browser:Browser,language:"en"|"de") {
 const folder=join(out,"compare-source-"+language), script=join(import.meta.dir,"compare-source-oracle.py");
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 const pane=await session(browser,language==="en"?"en-US":"de-DE","compare-source-"+language);
 const e:any={phase:"fixture",error:"",selectedBefore:false,staleText:"",rowsWhileStale:-1,selectedAfter:false};
 try {
  e.fixture=call("fixture",folder);e.phase="open";
  const opened=await pane.open(join(folder,"after.pdf"),180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(opened.notice);
  const panel=await windowPanel(pane,"pdf.compare",language==="en"?"Compare":"Vergleich");
  const pick=async()=>{const button=await uiControl(panel,"pdf-compare-pick");const [chooser]=await Promise.all([pane.page.waitForEvent("filechooser",{timeout:30000}),button.click()]);await chooser.setFiles(join(folder,"before.pdf"));};
  const row=()=>panel.locator("[data-ui-node-key=\"pdf-compare-change-0\"], [id$=\"/pdf-compare-change-0\"]").first();
  const select=async()=>{await row().waitFor({state:"visible",timeout:180000});const text=(await row().textContent()??"").trim();if(!text.includes("OLDWORD")||!text.includes("NEWWORD"))throw Error("unexpected difference: "+text);await (await uiControl(panel,"pdf-compare-change-0")).click();await pane.page.waitForFunction(()=>[...document.querySelectorAll("[data-ui-node-key=\"pdf-compare-change-0\"], [id$=\"/pdf-compare-change-0\"]")].some(n=>(n.textContent??"").trim().startsWith("● ")),null,{timeout:30000});return true};
  e.phase="compare";await pick();e.selectedBefore=await select();await pane.shot(language+"-compare-source-selected");
  e.phase="edit";const edit=await pane.insertText("FENCE COMMITTED MARKER");if(!edit.visible)throw Error("committed edit not visible");
  e.phase="save";const saved=await pane.save(language+"-compare-source-edited.pdf",180000);e.saved=call("saved",saved.path);
  e.phase="stale";await windowPanel(pane,"pdf.compare",language==="en"?"Compare":"Vergleich");
  const stale=panel.getByText(language==="en"?"The document changed. Run Compare again.":"Das Dokument wurde geändert. Vergleichen Sie erneut.",{exact:true});await stale.waitFor({state:"visible",timeout:60000});e.staleText=(await stale.textContent()??"").trim();
  e.rowsWhileStale=await panel.locator("[data-ui-node-key^=\"pdf-compare-change-\"], [id*=\"/pdf-compare-change-\"]").count();if(e.rowsWhileStale!==0)throw Error("stale row remains actionable");await pane.shot(language+"-compare-source-stale");
  e.phase="recompare";await pick();e.selectedAfter=await select();await pane.shot(language+"-compare-source-recompared");e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1400)}finally{verdicts.push({step:language+": Compare revision fence",pass:e.phase==="complete",evidence:e});try{consoleVerdict(language+" compare source",pane)}finally{await pane.context.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
