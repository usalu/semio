import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {consoleVerdict,out,runSteps,session,verdicts} from "./journey-kit.ts";
async function run(browser:Browser,language:"en"|"de") {
 const folder=join(out,"png-strict-"+language),script=join(import.meta.dir,"png-strict-oracle.py");
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1500));return JSON.parse(r.stdout.toString())};
 const pane=await session(browser,language==="en"?"en-US":"de-DE","png-strict-"+language);
 const e:any={phase:"fixture",error:"",hostJpeg:null,notice:null,unexpectedDownloads:[],settleMs:3000};
 try{
  e.fixture=call("fixture",folder);const opened=await pane.open(join(folder,"initial.pdf"),180000);if(!opened.notice.startsWith("shell.documentTransfer.file-opened|"))throw Error(opened.notice);
  await pane.page.evaluate(()=>{const proto=CanvasRenderingContext2D.prototype,original=proto.drawImage;let started=false;Object.defineProperty(window,"__strictJpegPaint",{value:{hash:"",width:0,height:0},configurable:true});proto.drawImage=function(...args:any[]){const result=Reflect.apply(original,this,args);const image=args[0];if(!started&&this.canvas.matches(".semio-canvas-2d-host canvas")&&this.canvas.getBoundingClientRect().width>0&&this.canvas.getBoundingClientRect().height>0&&image instanceof HTMLImageElement&&image.naturalWidth===1450&&image.naturalHeight===1450&&image.src.startsWith("data:image/jpeg;base64,")){started=true;const state=(window as any).__strictJpegPaint;state.width=image.naturalWidth;state.height=image.naturalHeight;const body=atob(image.src.slice("data:image/jpeg;base64,".length));const bytes=Uint8Array.from(body,c=>c.charCodeAt(0));void crypto.subtle.digest("SHA-256",bytes).then(hash=>{state.hash=Array.from(new Uint8Array(hash),v=>v.toString(16).padStart(2,"0")).join("")})}return result} as typeof proto.drawImage});
  e.phase="insert";await pane.act("go-to-page",{page:"2"});const [chooser]=await Promise.all([pane.page.waitForEvent("filechooser",{timeout:30000}),pane.act("insert-image",{page:"2",x:"150",y:"150",width:"300",height:"300"})]);await chooser.setFiles(join(folder,"source.jpg"));
  await pane.page.waitForFunction(expected=>(window as any).__strictJpegPaint?.hash===expected,e.fixture.jpegSha256,{timeout:90000});e.hostJpeg=await pane.page.evaluate(()=>(window as any).__strictJpegPaint);await pane.shot(language+"-strict-jpeg-page");
  e.phase="saved";const saved=await pane.save(language+"-strict-saved.pdf",180000);e.saved=call("saved",saved.path,join(folder,"source.jpg"));
  e.phase="control";const [good]=await Promise.all([pane.page.waitForEvent("download",{timeout:90000}),pane.act("export-document",{object:"png",extra:"1",x:"72"})]);const control=join(out,language+"-strict-control.png");await good.saveAs(control);e.control=call("png",control);
  e.phase="refusal";const received:string[]=[];const capture=(download:any)=>received.push(download.suggestedFilename());pane.page.on("download",capture);
  try{await pane.act("export-document",{object:"png",extra:"1,2",x:"72"});const code="stdio.pdf.png-export-image-unsupported";const text=language==="en"?"A visible image cannot be drawn in the PNG export. Try exporting as SVG. No PNG was downloaded.":"Ein sichtbares Bild kann beim PNG-Export nicht gezeichnet werden. Versuchen Sie den Export als SVG. Es wurde kein PNG heruntergeladen.";await pane.page.waitForFunction(({code,text})=>((window as any).__journeyAnnounced??[]).some((n:any)=>n.code===code&&n.text===text),{code,text},{timeout:90000});e.notice={code,text};await pane.page.waitForTimeout(e.settleMs);e.unexpectedDownloads=received;if(received.length)throw Error("partial download observed");}finally{pane.page.off("download",capture)}
  e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1400)}finally{verdicts.push({step:language+": strict PNG bundle refusal",pass:e.phase==="complete",evidence:e});try{consoleVerdict(language+" strict PNG",pane,/stdio\.pdf\.png-export-image-unsupported/u)}finally{await pane.context.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
