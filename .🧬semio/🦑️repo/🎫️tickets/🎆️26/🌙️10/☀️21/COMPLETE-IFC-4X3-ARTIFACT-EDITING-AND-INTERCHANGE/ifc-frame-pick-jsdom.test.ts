import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {readFileSync} from "node:fs";
import {app,frameSupersessionSource} from "./ifc-frame-supersession-overlay.ts";
const source=frameSupersessionSource(readFileSync(app,"utf8"));
const part=(start:string,end:string)=>{const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<0)throw Error(start);return source.slice(a,b);};
const functions=part("function frameInput(","function scheduleDraw()")+part("function* lastPaintedFirst(","const viewport = connectViewportInput");
const code=new Bun.Transpiler({loader:"ts"}).transformSync("let pickGeneration=0,rendered,measuring=false,operation,committedEntity=\"70\",selected=[];\nconst camera={yaw:0,pitch:0,zoom:1,panX:0,panY:0},view={},model={typePreview:undefined},entity={disabled:false},wireframe=false,devicePixelRatio=1,canvas=dom.window.document.querySelector(\"canvas\");\nObject.defineProperties(canvas,{clientWidth:{value:100},clientHeight:{value:100},width:{value:100},height:{value:100}});\ncanvas.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100});\nconst placedPreview=()=>view,activeSection=()=>undefined,performance={now:()=>0},hostContinuations={schedule(){}},requestOrdinarySelection=(id)=>selected.push(id);\n"+functions+"rendered={input:frameInput(),view,width:100,height:100,faces:[{points:[[0,0,0],[10,0,0],[0,10,0]],paint:{opacity:1},target:\"71\"}]};\nreturn {camera,selected,pickFace};");
test("a click cannot select through a frame captured for a different camera",()=>{const dom=new JSDOM("<canvas></canvas>");try{const h=Function("dom",code)(dom);h.camera.yaw=1;h.pickFace(1,1);expect(h.selected).toEqual([]);h.camera.yaw=0;h.pickFace(1,1);expect(h.selected).toEqual(["71"]);}finally{dom.window.close();}});
