import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import ts from "typescript";
import { JSDOM } from "jsdom";
import { leastIndex } from "d3-array";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/";
function find(path,names){const source=readFileSync(root+path,"utf8"),ast=ts.createSourceFile("source.ts",source,ts.ScriptTarget.Latest,true);const nodes=ast.statements.filter(n=>ts.isFunctionDeclaration(n)&&names.includes(n.name?.text));assert.equal(nodes.length,names.length,`missing ${names}`);return nodes.map(n=>n.getText(ast).replace(/^export /,"" )).join("\n");}
const src=find("📷️camera-math/🟦️.ts",["screenToWorldLogical"])+"\n"+find("🖱️cursors/🟦️.ts",["canvasCursorAtV1","createCanvasCursorTrackerV1"]);
const js=ts.transpileModule(src+"\nreturn createCanvasCursorTrackerV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,make=Function(js)();
const dom=new JSDOM("<div></div>"),host=dom.window.document.querySelector("div");host.getBoundingClientRect=()=>({left:10,top:20,right:210,bottom:120,width:200,height:100});let camera={x:0,y:0,zoom:1},zones=[{x:0,y:0,radius:5,cursor:"nwse-resize"}];
const tracker=make(()=>host,()=>camera,()=>zones),expected=()=>{const d=zones.map(z=>Math.hypot(z.x-camera.x,z.y-camera.y)),i=leastIndex(d);return i>=0&&d[i]<=zones[i].radius?zones[i].cursor:"";};
tracker.move(110,70);assert.equal(host.style.cursor,expected());zones=[];tracker.refresh();assert.equal(host.style.cursor,expected());zones=[{x:0,y:0,radius:5,cursor:"nwse-resize"}];tracker.refresh();assert.equal(host.style.cursor,expected());camera={x:20,y:0,zoom:1};tracker.refresh();assert.equal(host.style.cursor,expected());camera={x:0,y:0,zoom:1};tracker.leave();tracker.refresh();assert.equal(host.style.cursor,"");tracker.move(250,70);assert.equal(host.style.cursor,"");console.log("cursor tracks scene, camera, leave and outside; D3 oracle passed");

const hostSource=readFileSync(root+"🟦️.tsx","utf8");
for(const wire of ["cameraRef.subscribe(cursorTracker.refresh)","cursorTracker.move(event.clientX, event.clientY)","cursorTracker.leave(); onPresencePointerLeave()","cursorTracker.refresh(); else cursorTracker.leave()"]){assert(hostSource.includes(wire),`missing Canvas2dHost wiring: ${wire}`);}
console.log("Canvas2dHost camera, scene and pointer wiring present");
