import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {windowPanel} from "./sweep-attachments-draft.ts";
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";
async function run(browser:Browser,language:"en"|"de") {
 const folder=join(out,"compare-keyboard-"+language),script=join(import.meta.dir,"compare-source-oracle.py");
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 const pane=await session(browser,language==="en"?"en-US":"de-DE","compare-keyboard-"+language);
 const e:any={phase:"fixture",error:"",tabs:0,keyboardReached:false,initialSelected:null,activeMarker:false,activeSelected:null,focusRetained:false,ariaBefore:"",ariaAfter:""};
 try{
  e.fixture=call("fixture",folder);const opened=await pane.open(join(folder,"after.pdf"),180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(opened.notice);
  e.phase="surface-focus";const name=language==="en"?"Page canvas":"Seitenfläche";const surface=pane.page.getByRole("application",{name,exact:true});e.surfaceCount=await surface.count();if(e.surfaceCount!==1)throw Error("expected exactly one named PDF surface");e.surfaceTabIndex=await surface.getAttribute("tabindex");if(e.surfaceTabIndex!=="0")throw Error("PDF surface is not a sequential tab stop");e.surfaceTabs=0;e.surfaceFocused=false;for(let i=0;i<200;i++){await pane.page.keyboard.press("Tab");e.surfaceTabs=i+1;if(await surface.evaluate(node=>document.activeElement===node)){e.surfaceFocused=true;break}}if(!e.surfaceFocused)throw Error("named PDF surface was not reached by Tab");e.surfaceAria=await surface.ariaSnapshot();
  const panel=await windowPanel(pane,"pdf.compare",language==="en"?"Compare":"Vergleich");const picker=await uiControl(panel,"pdf-compare-pick");const [chooser]=await Promise.all([pane.page.waitForEvent("filechooser",{timeout:30000}),picker.click()]);await chooser.setFiles(join(folder,"before.pdf"));
  const row=()=>panel.locator("[data-ui-node-key=\"pdf-compare-change-0\"], [id$=\"/pdf-compare-change-0\"]").first();await row().waitFor({state:"visible",timeout:180000});const text=(await row().textContent()??"").trim();if(!text.includes("OLDWORD")||!text.includes("NEWWORD"))throw Error("unexpected difference: "+text);
  e.phase="keyboard-reach";for(let i=0;i<160;i++){await pane.page.keyboard.press("Tab");e.tabs=i+1;if(await row().evaluate(node=>node===document.activeElement||node.contains(document.activeElement))) {e.keyboardReached=true;break}}
  if(!e.keyboardReached)throw Error("Compare result was not reachable by Tab in 160 steps");e.initialSelected=await row().getAttribute("aria-selected");e.ariaBefore=await row().ariaSnapshot();
  e.phase="keyboard-activate";await pane.page.keyboard.press("Enter");await pane.page.waitForFunction(()=>[...document.querySelectorAll("[data-ui-node-key=\"pdf-compare-change-0\"], [id$=\"/pdf-compare-change-0\"]")].some(n=>(n.textContent??"").trim().startsWith("● ")),null,{timeout:30000});
  e.activeMarker=true;e.activeSelected=await row().getAttribute("aria-selected");e.focusRetained=await row().evaluate(node=>node===document.activeElement||node.contains(document.activeElement));e.ariaAfter=await row().ariaSnapshot();await pane.shot(language+"-compare-keyboard-active");
  if(e.activeSelected!=="true")throw Error("active Compare row is not exposed as selected");if(!e.focusRetained)throw Error("keyboard focus lost after row activation");e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1400)}finally{verdicts.push({step:language+": Compare keyboard active state",pass:e.phase==="complete",evidence:e});try{consoleVerdict(language+" compare keyboard",pane)}finally{await pane.context.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
