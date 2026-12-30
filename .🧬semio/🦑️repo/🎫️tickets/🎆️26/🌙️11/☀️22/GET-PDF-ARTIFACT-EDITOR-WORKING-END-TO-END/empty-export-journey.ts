import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {consoleVerdict,fixture,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";
const ids=["pdf-export-png","pdf-export-png-print","pdf-export-all-png","pdf-export-svg","pdf-export-all-svg","pdf-export-images","pdf-export-text","pdf-print"];
const labels={en:{empty:"No pages",title:"Unsaved changes",proceed:"Start new",insert:"Insert first page",security:"Security",full:"Security and export",png:"Export this page as PNG at 150 ppi",svg:"Export this page as SVG"},de:{empty:"Keine Seiten",title:"Nicht gespeicherte Änderungen",proceed:"Neu beginnen",insert:"Erste Seite einfügen",security:"Sicherheit",full:"Sicherheit und Export",png:"Diese Seite als PNG mit 150 ppi exportieren",svg:"Diese Seite als SVG exportieren"}};
const selector=(id:string)=>`[data-ui-node-key="${id}"],[id$="/${id}"]`;
async function run(browser:Browser,language:"en"|"de"){
 const pane=await session(browser,language==="en"?"en-US":"de-DE","empty-export-"+language),e:any={phase:"open",error:"",language};
 try{
  const opened=await pane.open(fixture,180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error("fixture open not confirmed");
  const marker=await pane.insertText("NEW DIALOG DIRTY MARKER");if(!marker.visible)throw Error("dirty edit not visible");
  e.phase="new-dialog";await pane.page.locator('[id="framework.document.new"]').click();
  const dialog=pane.page.getByRole("alertdialog",{name:labels[language].title,exact:true});await dialog.waitFor({state:"visible",timeout:30000});
  e.dialog=await dialog.isVisible();await dialog.getByRole("button",{name:labels[language].proceed,exact:true}).click();
  e.phase="empty";await pane.showTab("pdf.object");await pane.page.getByText(labels[language].empty,{exact:true}).first().waitFor({state:"visible",timeout:120000});
  const insert=await uiControl(pane.page,"pdf-insert-page");if(!(await insert.textContent()??"").includes(labels[language].insert))throw Error("first page action not localized");
  const security=await uiControl(pane.page,"pdf-object-security");e.emptySecurity=(await security.textContent()??"").trim();if(!e.emptySecurity.includes(labels[language].security)||e.emptySecurity.includes(labels[language].full))throw Error("wrong empty security label");
  e.emptyCounts={};for(const id of ids)e.emptyCounts[id]=await pane.page.locator(selector(id)).count();if(Object.values(e.emptyCounts).some(n=>n!==0))throw Error("empty export or print action present");await pane.shot(language+"-empty-export");
  e.phase="insert";await insert.click();const png=await uiControl(pane.page,"pdf-export-png"),svg=await uiControl(pane.page,"pdf-export-svg");await png.waitFor({state:"visible",timeout:120000});await svg.waitFor({state:"visible",timeout:30000});
  e.png=(await png.textContent()??"").trim();e.svg=(await svg.textContent()??"").trim();if(!e.png.includes(labels[language].png)||!e.svg.includes(labels[language].svg))throw Error("missing localized PNG/SVG actions");
  e.fullSecurity=(await (await uiControl(pane.page,"pdf-object-security")).textContent()??"").trim();if(!e.fullSecurity.includes(labels[language].full))throw Error("full security and export label missing");
  await pane.shot(language+"-first-page-export");e.phase="save";const saved=await pane.save(language+"-empty-first-page.pdf",120000);const r=Bun.spawnSync([...python,join(import.meta.dir,"empty-export-oracle.py"),saved.path],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1000));e.saved=JSON.parse(r.stdout.toString());e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:language+": empty export transition",pass:e.phase==="complete",evidence:e});try{consoleVerdict(language+" empty export",pane)}finally{await pane.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
