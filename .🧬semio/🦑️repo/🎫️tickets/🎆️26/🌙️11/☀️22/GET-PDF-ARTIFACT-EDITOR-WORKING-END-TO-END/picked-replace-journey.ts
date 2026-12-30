import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {consoleVerdict,out,runSteps,session,verdicts} from "./journey-kit.ts";
async function run(browser:Browser,language:"en"|"de") {
 const folder=join(out,"picked-replace-"+language),script=join(import.meta.dir,"picked-replace-oracle.py");
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 const pane=await session(browser,language==="en"?"en-US":"de-DE","picked-replace-"+language);
 const e:any={phase:"fixture",error:"",picker:false,reopened:false};
 try{
  e.fixture=call("fixture",folder);e.phase="open";const opened=await pane.open(join(folder,"target.pdf"),180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(opened.notice);
  e.phase="replace";const [chooser]=await Promise.all([pane.page.waitForEvent("filechooser",{timeout:30000}),pane.act("replace-page-pick",{page:"1",extra:"2"})]);e.picker=true;await chooser.setFiles(join(folder,"small.pdf"));
  if(!await pane.shows("PICKED TWO",90000))throw Error("chosen second page did not become visible");await pane.shot(language+"-picked-replace");
  e.phase="save";const saved=await pane.save(language+"-picked-replaced.pdf",180000);e.saved=call("saved",saved.path);
  e.phase="reopen";const reopened=await pane.open(saved.path,180000);if(!reopened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(reopened.notice);if(!await pane.shows("PICKED TWO",60000))throw Error("reopened page not visible");const again=await pane.save(language+"-picked-reopened.pdf",180000);e.again=call("saved",again.path);e.reopened=true;e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1400)}finally{verdicts.push({step:language+": picked PDF replacement survives reopen",pass:e.phase==="complete",evidence:e});try{consoleVerdict(language+" picked replacement",pane)}finally{await pane.context.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
