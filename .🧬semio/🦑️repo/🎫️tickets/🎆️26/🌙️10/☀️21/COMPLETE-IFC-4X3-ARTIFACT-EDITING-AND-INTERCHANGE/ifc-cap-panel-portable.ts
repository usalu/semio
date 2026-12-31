/** 📦 Builds an isolated, source-pinned selected-face panel without ordinary writes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype"),here=import.meta.dirname;
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
function replaceOnce(s:string,from:string,to:string){assert.equal(s.split(from).length,2,from);return s.replace(from,()=>to);}
const appFile=join(directory,"app.ts"),htmlFile=join(directory,"index.html"),build=join(directory,"build.ts");
let app=readFileSync(appFile,"utf8"),html=readFileSync(htmlFile,"utf8");
assert.equal(hash(app),"f5bb25b22b19f279785a287f2498c99077283b0e884694ab36673e14ec8791f8");
assert.equal(hash(html),"203ee075bb6b9fbd751c0de9e1400fb68c700040fe92a8a6bd98e44b674c5746");
const ui=String.raw`const capPanel=element<HTMLDivElement>("advanced-cap-panel"),capButton=element<HTMLButtonElement>("advanced-cap-show"),capStop=element<HTMLButtonElement>("advanced-cap-stop"),capCanvas=element<HTMLCanvasElement>("advanced-cap-canvas"),capStatus=element<HTMLParagraphElement>("advanced-cap-status");
let capController:AbortController|undefined;
let capStamp:{owner:Model;source:ModelSource;edit:object;selected:string}|undefined;
let capState:{kind:"idle"|"working"|"failed"|"cancelled"}|{kind:"done";faceId:bigint}={kind:"idle"};
const capWords=()=>locale==="de"?{show:"Geprüfte ebene Fläche suchen",stop:"Flächenprüfung abbrechen",working:"Ursprüngliche Flächenbegrenzung wird geprüft",done:(id:bigint)=>"Fläche #"+id+" in lokalen Koordinaten. Vollständiger Körper nicht darstellbar. Nicht für Messungen.",failed:"Keine eindeutig geprüfte ebene Fläche gefunden.",cancelled:"Flächenprüfung abgebrochen."}:{show:"Find a verified planar face",stop:"Cancel face check",working:"Checking the original face boundary",done:(id:bigint)=>"Face #"+id+" in local coordinates. Whole-solid preview unavailable. Not for measurement.",failed:"No uniquely verified planar face was found.",cancelled:"Face check cancelled."};
function localizeCapPanel():void{
 const words=capWords();capPanel.lang=locale??"";capButton.textContent=words.show;capStop.textContent=words.stop;
 capStatus.textContent=capState.kind==="idle"?"":capState.kind==="done"?words.done(capState.faceId):words[capState.kind];
 if(capState.kind==="done")capCanvas.setAttribute("aria-label",words.done(capState.faceId));else capCanvas.removeAttribute("aria-label");
}
function capEligible(owner:Model|undefined,selected:string):owner is Model{
 return !!(locale&&owner&&owner.source.edition==="IFC4X3_ADD2"&&!owner.source.history&&/^\d+$/u.test(selected)&&
  owner.placed.findings.some(f=>f.code==="geometry.unsupported-item"&&f.message.includes("IFCADVANCEDBREP")&&f.entityIds.some(id=>String(id)===selected)));
}
function resetCapPanel():void{
 const owner=model,selected=entity.value,eligible=capEligible(owner,selected);
 if(eligible&&capStamp?.owner===owner&&capStamp.source===owner.source&&capStamp.edit===editIdentity&&capStamp.selected===selected){localizeCapPanel();return;}
 capController?.abort();capController=undefined;capStamp=eligible?{owner,source:owner.source,edit:editIdentity,selected}:undefined;
 capState={kind:"idle"};capCanvas.hidden=true;capPanel.hidden=!eligible;capStop.hidden=true;capButton.disabled=false;localizeCapPanel();
}
function refreshCapPanel():void{if(capStamp&&(!capEligible(model,entity.value)||model!==capStamp.owner||model.source!==capStamp.source||editIdentity!==capStamp.edit||entity.value!==capStamp.selected))resetCapPanel();}
capStop.onclick=()=>{capController?.abort();capController=undefined;capStop.hidden=true;capButton.disabled=false;capState={kind:"cancelled"};localizeCapPanel();};
capButton.onclick=()=>{
 const owner=model,source=owner?.source,selected=entity.value,edit=editIdentity;
 if(!capEligible(owner,selected)||!source||source.edition!=="IFC4X3_ADD2"||source.history)return;
 capController?.abort();const controller=new AbortController();capController=controller;capStamp={owner,source,edit,selected};
 capCanvas.hidden=true;capButton.disabled=true;capStop.hidden=false;capState={kind:"working"};localizeCapPanel();
 void inspectCapPanel(source.snapshot,owner.original,BigInt(selected),controller.signal).then(result=>{
  if(controller.signal.aborted||capController!==controller||model!==owner||owner.source!==source||editIdentity!==edit||entity.value!==selected)return;
  const context=capCanvas.getContext("2d");if(!context)throw Error("cap.canvas");
  const a=(result.axis+1)%3,b=(result.axis+2)%3,xs=result.positions.map(p=>p[a]!),ys=result.positions.map(p=>p[b]!);
  const minX=Math.min(...xs),maxX=Math.max(...xs),minY=Math.min(...ys),maxY=Math.max(...ys),span=Math.max(maxX-minX,maxY-minY),scale=200/span,cx=minX/2+maxX/2,cy=minY/2+maxY/2;
  if(!(span>0)||![span,scale,cx,cy].every(Number.isFinite))throw Error("cap.bounds");
  context.clearRect(0,0,240,240);context.fillStyle="#78b3c9";context.strokeStyle="#183a48";context.lineWidth=2;context.beginPath();
  result.positions.forEach((point,index)=>{const x=120+(point[a]!-cx)*scale,y=120-(point[b]!-cy)*scale;if(index===0)context.moveTo(x,y);else context.lineTo(x,y);});
  context.closePath();context.fill();context.stroke();capCanvas.hidden=false;capState={kind:"done",faceId:result.faceId};localizeCapPanel();
 }).catch(()=>{if(!controller.signal.aborted&&capController===controller){capState={kind:"failed"};localizeCapPanel();}}).finally(()=>{if(capController===controller){capController=undefined;capStop.hidden=true;capButton.disabled=false;}});
};
`;
/** 🧩 Applies the panel to another uniquely anchored app source. */
export function applyCapPanelApp(source:string):string {
 let app=source;
app='import {inspectCapPanel} from "./ifc-cap-panel-source.ts";\n'+app;
app=replaceOnce(app,'  committedEntity = entity.value;\n  if (entity.value !== propertyCreateOwner)', '  committedEntity = entity.value;\n  resetCapPanel();\n  if (entity.value !== propertyCreateOwner)');
app=replaceOnce(app,'function updateControls(): void {\n  updateFrameFailure();','function updateControls(): void {\n  refreshCapPanel();\n  updateFrameFailure();');
app=replaceOnce(app,'  locale = selected;\n  document.documentElement.lang = selected;','  locale = selected;\n  resetCapPanel();\n  document.documentElement.lang = selected;');
app=replaceOnce(app,'window.addEventListener("resize", scheduleDraw);',ui+'\nwindow.addEventListener("resize", scheduleDraw);');
 return app;
}
/** 🧩 Adds the accessible panel to another uniquely anchored HTML source. */
export function applyCapPanelHtml(source:string):string {
 let html=source;
html=replaceOnce(html,'<label><span id="global-id-label"></span>', '<div id="advanced-cap-panel" hidden><button type="button" id="advanced-cap-show"></button> <button type="button" id="advanced-cap-stop" hidden></button><p id="advanced-cap-status" role="status" aria-live="polite"></p><canvas id="advanced-cap-canvas" width="240" height="240" role="img" hidden></canvas></div>\n              <label><span id="global-id-label"></span>');
 return html;
}
app=applyCapPanelApp(app);html=applyCapPanelHtml(html);
for(const [file,pin] of [["ifc-cap-panel-source.ts","19c2ca68d05386cfe064f7249e844ce29a8d008e9b797bc4e6b9985321967261"],["ifc-axis-aligned-advanced-cap.ts","f71e30cff098ef84932fea47f706e2f34e64476da0b54eaa9187cf48d4cef6c3"],["ifc-straight-advanced-boundary.ts","75604307b984826fe833f5d8c83a0a783ff9c5ae75b11624ddab511c8ca347c4"]] as const)assert.equal(hash(readFileSync(join(here,file),"utf8")),pin,file);
const boundary=readFileSync(join(here,"ifc-straight-advanced-boundary.ts"),"utf8").replaceAll('../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/','../');
const cap=readFileSync(join(here,"ifc-axis-aligned-advanced-cap.ts"),"utf8").replaceAll('../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/','../').replaceAll('../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/','../../../../../📐️geometry/');
export const updates=new Map<string,string>([[appFile,app],[htmlFile,html],[join(directory,"ifc-cap-panel-source.ts"),readFileSync(join(here,"ifc-cap-panel-source.ts"),"utf8")],[join(directory,"ifc-axis-aligned-advanced-cap.ts"),cap],[join(directory,"ifc-straight-advanced-boundary.ts"),boundary]]);
export const plan=[...updates].map(([file,next])=>({file:relative(process.cwd(),file),before:file===appFile?"f5bb25b22b19f279785a287f2498c99077283b0e884694ab36673e14ec8791f8":file===htmlFile?"203ee075bb6b9fbd751c0de9e1400fb68c700040fe92a8a6bd98e44b674c5746":null,after:hash(next),bytes:Buffer.byteLength(next)}));
if(import.meta.main)await standaloneReleaseCommand({app:appFile,html:htmlFile,build,scope:"ifc-advanced-cap-panel",updates,plan,planFile:"ifc-standalone-r8329-plan.json"});
