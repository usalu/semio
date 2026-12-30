import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";
async function run(browser:Browser,language:"en"|"de"){
 const pane=await session(browser,language==="en"?"en-US":"de-DE","svg-layers-"+language),e:any={phase:"fixture",error:"",language};
 const call=(script:string,...args:string[])=>{const r=Bun.spawnSync([...python,join(import.meta.dir,script),...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return r.stdout.toString()};
 try{
  const path=join(out,language+"-svg-layers.pdf");call("svg-optional-content-oracle.py","fixture",path);e.fixture=JSON.parse(call("svg-layers-output.py","source",path));
  const opened=await pane.open(path,180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error("fixture open not confirmed");
  await pane.showTab("pdf.object");e.phase="svg";const svg=await uiControl(pane.page,"pdf-export-svg");if(!(await svg.textContent()??"").includes(language==="en"?"Export this page as SVG":"Diese Seite als SVG exportieren"))throw Error("incorrect SVG action");
  const [svgDownload]=await Promise.all([pane.page.waitForEvent("download",{timeout:120000}),svg.click()]);e.svgName=svgDownload.suggestedFilename();const svgPath=join(out,language+"-svg-layers.svg");await svgDownload.saveAs(svgPath);e.svg=JSON.parse(call("svg-layers-output.py","svg",svgPath));
  e.phase="text";const text=await uiControl(pane.page,"pdf-export-text");if(!(await text.textContent()??"").includes(language==="en"?"Export the document as text":"Dokument als Text exportieren"))throw Error("incorrect text action");
  const [textDownload]=await Promise.all([pane.page.waitForEvent("download",{timeout:120000}),text.click()]);e.textName=textDownload.suggestedFilename();const textPath=join(out,language+"-svg-layers.txt");await textDownload.saveAs(textPath);e.text=JSON.parse(call("svg-layers-output.py","text",textPath));await pane.shot(language+"-svg-layers");e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:language+": SVG optional content",pass:e.phase==="complete",evidence:e});try{consoleVerdict(language+" SVG optional content",pane)}finally{await pane.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
