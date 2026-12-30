import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { panel, rowIndex } from "./sweep-attachments-draft.ts";
import { consoleVerdict, out, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
async function run(browser: Browser, language: "en" | "de") {
 const folder=join(out,"attachment-reference-"+language),script=join(import.meta.dir,"attachment-reference-journey-oracle.py");
 const invoke=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:"pipe",stderr:"pipe",timeout:30000});if(r.exitCode!==0)throw Error((r.stderr.toString()+r.stdout.toString()).slice(-1800));return JSON.parse(r.stdout.toString().trim());};
 const pane=await session(browser,language==="en"?"en-US":"de-DE","attachment-reference-"+language);const evidence:any={phase:"fixture",error:""};
 try {
  evidence.source=invoke("fixture",folder);evidence.phase="open";const opened=await pane.open(join(folder,"source.pdf"));if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(opened.notice);
  let body=await panel(pane,language);for(const n of ["held.txt","sibling.txt"])await body.getByText(n,{exact:false}).first().waitFor({state:"visible",timeout:30000});
  evidence.phase="refusal";const held=await rowIndex(pane,"held.txt");await (await uiControl(pane.page,"pdf-attachment-"+held+"-remove")).click();
  const expectedNotice=language==="en"?"This attachment is used by an annotation, bookmark, or document action.":"Dieser Anhang wird von einer Anmerkung, einem Lesezeichen oder einer Dokumentaktion verwendet.";const notice=pane.page.getByText(expectedNotice,{exact:true}).first();await notice.waitFor({state:"visible",timeout:30000});evidence.notice=await notice.textContent();
  await body.getByText("held.txt",{exact:false}).first().waitFor({state:"visible"});evidence.phase="remove-sibling";const sibling=await rowIndex(pane,"sibling.txt");await (await uiControl(pane.page,"pdf-attachment-"+sibling+"-remove")).click();await body.getByText("sibling.txt",{exact:false}).first().waitFor({state:"hidden",timeout:60000});
  evidence.phase="save";const save=await pane.save(language+"-attachment-reference.pdf",180000);if(!save.bytes.byteLength)throw Error("empty save");evidence.saved=invoke("check",save.path,"removed");
  evidence.phase="reopen";const reopened=await pane.open(save.path);if(!reopened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(reopened.notice);body=await panel(pane,language);await body.getByText("held.txt",{exact:false}).first().waitFor({state:"visible",timeout:60000});if(await body.getByText("sibling.txt",{exact:false}).count())throw Error("sibling reappeared");const again=await pane.save(language+"-attachment-reference-reopened.pdf",180000);evidence.reopened=invoke("check",again.path,"removed");evidence.phase="complete";
 }catch(error){evidence.error=String(error).slice(0,1200)}finally{verdicts.push({step:language+": referenced attachment removal",pass:evidence.phase==="complete",evidence});try{consoleVerdict(language+" attachment reference",pane)}finally{await pane.context.close()}}
}
await runSteps(["en","de"],{en:browser=>run(browser,"en"),de:browser=>run(browser,"de")});
