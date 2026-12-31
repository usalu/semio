import maskedLasso from "./masked-lasso.json";
import maskedEnclosing from "./masked-enclosing.json";
import maskedCrossing from "./masked-crossing.json";
import nestedMatte from "./nested-matte.json";
import {stock,owned} from "../../../../🧪️tests/🎟️funding/🟦️.ts";
/** 🖱️ Complete-cache picks agree across grants and independent rendered SVG paint. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import {readFileSync} from "node:fs";
import {builtinFontLocations} from "@semio-tech/framework/2d/text/font/catalog";
import {Box2,Matrix3,Vector2} from "three";
import inactiveMatte from "../../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/inactive-matte.json";
import {preparedSceneNodes,preparedSceneBounds,preparedSceneSelectionBounds} from "../../../../../👁️view/🟦️.ts";
import rows from "../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/📋️prepare/🎯️query/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import cull from "../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/📋️prepare/🎯️query/📦️cull/🔣️.json";
import vectorRows from "../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json";
import {DocumentVectorJob} from "../../../../../📋️prepare/🟦️.ts";
import {ScenePaintJob,PreparedSceneCloseJob,type PreparedScene} from "../../../🟦️.ts";
import {PreparedScenePickJob,preparedSelectionBounds,type PreparedSceneIdentity,type PreparedScenePick} from "../../🟦️.ts";
import {admitted,drawingArtifactFixture,drawingLayersFixture,unicodeSourceBytes} from "../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
import prepareRows from "../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json";
const identity:PreparedSceneIdentity={source:{instance:710034,base:"9007199254740993",generation:"18446744073709551615",revision:Array(32).fill(3)},build:"9007199254740993",flatness:.001};
const validatePick=new Ajv({strict:true}).compile<PreparedScenePick>(schema);
const pick=(value:unknown):PreparedScenePick=>admitted(validatePick,value,"scene pick");
function scene(name:string,patch?:(layers:any[])=>void):PreparedScene{const row=vectorRows.find(r=>r.name===name)!,doc=drawingArtifactFixture(row.document) as any;patch?.(doc.layers);const vector=new DocumentVectorJob(owned(doc),row.limits,row.algorithms);while(!vector.advance(4096,stock(4096)).done){if(vector.needsFontSources())vector.admitFontSources(builtinFontLocations().map(source=>({family:source.family,id:source.id,bytes:new Uint8Array(readFileSync(source.url))})),unicodeSourceBytes());}const moved=vector.intoRetirement();while(!moved.job.advance(4096,stock(4096)).done){}const paint=new ScenePaintJob(moved.output!,.001,{maxNodes:1024,maxSegments:65536,maxPoints:262144,maxContours:65536,maxWork:1e9});while(!paint.advance(4096,stock(4096)).done){}const ready=paint.intoRetirement();while(!ready.job.advance(4096,stock(4096)).done){}return ready.output!;}
function close(scene:PreparedScene):void{const job=new PreparedSceneCloseJob(scene);while(!job.advance(4096,stock(4096)).done){}}
test("prepared scene picking uses actual resolved paint in front-to-back order with immutable cache",async()=>{
 const ajv=new Ajv({strict:true});for(const row of rows)expect(ajv.compile(schema)(row.query)).toBe(true);let svgSamples=0;
 for(const row of rows)for(const grant of [1,7,4096]){
  const ready=scene(row.source),before=structuredClone(ready.geometry),job=new PreparedScenePickJob(identity,pick(row.query),256);let work=0;
  expect(()=>job.result(identity)).toThrow(/incomplete/);
  for(let n=0;n<2000000;n++){const p=job.advance(ready,identity,grant);expect(ajv.compile(schema.$defs.progress)(p)).toBe(true);expect(p.work-work).toBeGreaterThan(0);expect(p.work-work).toBeLessThanOrEqual(grant);work=p.work;if(p.done)break;}
  expect(job.result(identity).map(index=>ready.plan.nodes.at(index)!.id),`${row.source} ${JSON.stringify(row.query)}`).toEqual(row.expected);expect(ready.geometry).toEqual(before);
  const fixture=vectorRows.find(r=>r.name===row.source)!,oracle=fixture.oracle as any;
  const picked=pick(row.query);if(picked.kind==="point"&&oracle){const paths=oracle.paths??[{d:oracle.d,matrix:oracle.matrix}],svg=`<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16">${paths.map((p:any)=>`<path d="${p.d}" transform="matrix(${p.matrix.join(" ")})" fill="black"/>`).join("")}</svg>`,pixels=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();expect(pixels[(Math.floor(picked.point[1])*16+Math.floor(picked.point[0]))*4+3]!>127).toBe(row.expected.length>0);svgSamples++;}
  close(ready);
 }
});
test("crossing rectangle selection agrees with independent rendered SVG paint",async()=>{
 const validate=new Ajv({strict:true}).compile(schema);for(const row of rows)expect(validate(row.query)).toBe(true);let samples=0;
 for(const row of rows){if(row.query.kind!=="rectangle"||!row.query.crossing)continue;
  const q=row.query,fixture=vectorRows.find(r=>r.name===row.source)!,oracle=fixture.oracle as any;
  expect(oracle).toBeDefined();const paths=oracle.paths??[{d:oracle.d,matrix:oracle.matrix}],svg=`<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 16 16">${paths.map((p:any)=>`<path d="${p.d}" transform="matrix(${p.matrix.join(" ")})" fill="black"/>`).join("")}</svg>`,pixels=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
  let painted=false;for(let y=Math.max(0,Math.ceil(Math.min(q.start[1],q.end[1])*4));y<Math.min(64,Math.floor(Math.max(q.start[1],q.end[1])*4));y++)for(let x=Math.max(0,Math.ceil(Math.min(q.start[0],q.end[0])*4));x<Math.min(64,Math.floor(Math.max(q.start[0],q.end[0])*4));x++){painted ||=pixels[(y*64+x)*4+3]!>127;samples++;}
  expect(painted).toBe(row.expected.length>0);const ready=scene(row.source),job=new PreparedScenePickJob(identity,pick(q),256);try{while(!job.advance(ready,identity,1).done){}expect(job.result(identity).map(index=>ready.plan.nodes.at(index)!.id),`${row.source} ${JSON.stringify(row.query)}`).toEqual(row.expected);}finally{close(ready);}
 }
 expect(samples).toBeGreaterThan(0);
});
test("lasso containment agrees with independent SVG masks for actual affine paint",async()=>{
 let comparisons=0;
 for(const row of rows){const picked=pick(row.query);if(picked.kind!=="lasso")continue;
  const fixture=vectorRows.find(r=>r.name===row.source)!,oracle=fixture.oracle as any,expected=fixture.expected as any;
  const paths: {id:string;d:string;matrix:number[]}[]=(row as any).oracle??(oracle?(oracle.paths??[{d:oracle.d,matrix:oracle.matrix}]).map((p:any)=>({...p,id:"result"})):(expected?.nodes??[]).filter((n:any)=>n.visible&&n.opacity>0&&n.lockedAncestors===0&&n.content.kind!=="group").map((n:any)=>({id:n.id,matrix:n.transform,d:n.content.kind==="path"?n.content.segments.map((s:any)=>s.kind==="close"?"Z":`${s.kind==="move"?"M":"L"}${s.to.join(" ")}`).join(" "):`M0 0H${n.content.width}V${n.content.height}H0Z`})));
  const polygon=picked.points.map(p=>p.join(" ")).join(" "),points=picked.points,x=Math.min(...points.map(p=>p[0]!))-1,y=Math.min(...points.map(p=>p[1]!))-1,w=Math.max(...points.map(p=>p[0]!))-x+1,h=Math.max(...points.map(p=>p[1]!))-y+1;
  const render=(body:string)=>sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160" viewBox="${x} ${y} ${w} ${h}">${body}</svg>`)).ensureAlpha().raw().toBuffer();
  const ids:string[]=[];
  for(const p of paths){const shape=`<path d="${p.d}" transform="matrix(${p.matrix.join(" ")})" fill="black"/>`,outside=await render(`<defs><mask id="outside" maskUnits="userSpaceOnUse" x="${x}" y="${y}" width="${w}" height="${h}"><rect x="${x}" y="${y}" width="${w}" height="${h}" fill="white"/><polygon points="${polygon}" fill="black" fill-rule="evenodd"/></mask></defs><g mask="url(#outside)">${shape}</g>`),all=await render(shape);let painted=0,excluded=0;for(let at=3;at<all.length;at+=4){if(all[at]!>127)painted++;if(outside[at]!>127)excluded++;}if(painted>0&&excluded===0)ids.unshift(p.id);comparisons++;}
  expect(ids).toEqual(row.expected);
  const ready=scene(row.source),job=new PreparedScenePickJob(identity,pick(row.query),256);try{while(!job.advance(ready,identity,1).done){}expect(job.result(identity).map(i=>ready.plan.nodes.at(i)!.id),row.source).toEqual(ids);}finally{close(ready);}
 }
 expect(comparisons).toBeGreaterThan(0);
});
test("scene pick pending output, authority, precision, cancellation and capacity refuse without cache edits",()=>{
 const ready=scene("shared asset geometry"),before=structuredClone(ready.geometry),query={kind:"rectangle",start:[-1,-1],end:[3,2],crossing:false}as const;
 const job=new PreparedScenePickJob(identity,query,1);expect(()=>{while(!job.advance(ready,identity,7).done){}}).toThrow("drawing.operation.prepared-scene-query-exceeds-result-capacity");expect(()=>job.result(identity)).toThrow("drawing.operation.prepared-scene-query-exceeds-result-capacity");expect(ready.geometry).toEqual(before);
 for(const grant of [0,-1,.5,NaN,Infinity,Number.MAX_SAFE_INTEGER+1])expect(()=>new PreparedScenePickJob(identity,query,256).advance(ready,identity,grant)).toThrow(/grant/);
 const cancelled=new PreparedScenePickJob(identity,query,256);cancelled.advance(ready,identity,1);cancelled.cancel();expect(()=>cancelled.advance(ready,identity,1)).toThrow(/cancel/);expect(()=>cancelled.result(identity)).toThrow(/cancel/);
 const stale=new PreparedScenePickJob(identity,query,256);stale.advance(ready,identity,1);expect(()=>stale.advance(ready,{...identity,build:"9007199254740992"},1)).toThrow(/authority/);expect(()=>stale.result(identity)).toThrow(/authority/);
 expect(()=>new PreparedScenePickJob(identity,{kind:"point",point:[0,0],tolerance:0,requiredFlatness:.0005},256)).toThrow(/precision/);
 expect(ready.geometry).toEqual(before);close(ready);
});
test("crossing rectangle boundary work refuses cancellation and changed cache authority privately",()=>{
 const row=rows.find(r=>r.query.kind==="rectangle"&&r.query.crossing&&!r.expected.length)!,ready=scene(row.source),before=structuredClone(ready.geometry);
 try{for(const action of ["cancel","build","precision"]){const job=new PreparedScenePickJob(identity,pick(row.query),256);while(job.advance(ready,identity,1).phase!=="paint"){}expect(job.advance(ready,identity,20).done).toBe(false);expect(()=>job.result(identity)).toThrow(/incomplete/);if(action==="cancel")job.cancel();const live=action==="build"?{...identity,build:"9007199254740992"}:identity;if(action==="precision")ready.flatness=.002;expect(()=>job.advance(ready,live,1)).toThrow(action==="cancel"?/cancel/:action==="build"?/authority/:/precision/);ready.flatness=.001;expect(()=>job.result(identity)).toThrow();expect(ready.geometry).toEqual(before);}}finally{close(ready);}
});
test("lasso segment partitions stay private across cancellation and changed cache authority",()=>{
 const row=rows.find(r=>r.source==="group full affine"&&r.query.kind==="lasso"&&r.expected.length)!,ready=scene(row.source),before=structuredClone(ready.geometry);
 try{for(const action of ["cancel","build","precision"]){const job=new PreparedScenePickJob(identity,pick(row.query),256);let work=0;for(let n=0;n<1000;n++){const p=job.advance(ready,identity,1);work=p.work;if(p.phase==="paint")break;}expect(job.advance(ready,identity,20).done).toBe(false);expect(()=>job.result(identity)).toThrow(/incomplete/);if(action==="cancel")job.cancel();const live=action==="build"?{...identity,build:"9007199254740992"}:identity;if(action==="precision")ready.geometry[1]!.paint.kind==="path"&&(ready.geometry[1]!.paint.regions.flatness=.002);expect(()=>job.advance(ready,live,1)).toThrow(action==="cancel"?/cancel/:action==="build"?/authority/:/precision/);if(ready.geometry[1]!.paint.kind==="path")ready.geometry[1]!.paint.regions.flatness=.001;expect(()=>job.result(identity)).toThrow();expect(ready.geometry).toEqual(before);expect(work).toBeGreaterThan(0);}}
 finally{close(ready);}
});
test("cached selection bounds use the same unlocked selected group prefix as pointer handles",()=>{
 const ready=scene("group full affine"),matrix=new Matrix3().set(2,1,22,0,3,34,0,0,1),oracle=new Box2().setFromPoints([[0,0],[2,0],[2,1],[0,1]].map(([x,y])=>new Vector2(x,y).applyMatrix3(matrix)));expect([oracle.min.x,oracle.min.y,oracle.max.x,oracle.max.y]).toEqual([22,34,27,37]);expect(preparedSelectionBounds(ready,["group"])).toEqual([22,34,27,37]);expect(preparedSelectionBounds(ready,["child"])).toEqual([22,34,27,37]);
 close(ready);const locked=scene("group full affine",layers=>{layers[0].children[0].locked=true;});expect(preparedSelectionBounds(locked,["group"])).toEqual([22,34,27,37]);expect(preparedSelectionBounds(locked,["child"])).toBeNull();close(locked);
 const hidden=scene("hidden ancestor retains child");expect(preparedSelectionBounds(hidden,["group"])).toBeNull();close(hidden);
});
test("late lasso interior work refuses cancellation and changed authority with no published hits",()=>{
 const row=rows.find(r=>"name" in r&&r.name==="twice traced island cancels")!,ready=scene(row.source),before=structuredClone(ready.geometry),complete=new PreparedScenePickJob(identity,pick(row.query),256);let work=0;
 try{while(true){const progress=complete.advance(ready,identity,1);work=progress.work;if(progress.done)break;}expect(complete.result(identity).map(i=>ready.plan.nodes.at(i)!.id)).toEqual(["child"]);expect(work).toBeGreaterThan(32);
  for(const action of ["cancel","build","precision"]){const job=new PreparedScenePickJob(identity,pick(row.query),256),progress=job.advance(ready,identity,work-16);expect(progress.phase).toBe("paint");expect(progress.done).toBe(false);expect(()=>job.result(identity)).toThrow(/incomplete/);if(action==="cancel")job.cancel();const live=action==="build"?{...identity,build:"9007199254740992"}:identity;const paint=ready.geometry[1]!.paint;if(action==="precision"&&paint.kind==="path")paint.regions.flatness=.002;expect(()=>job.advance(ready,live,1)).toThrow(action==="cancel"?/cancel/:action==="build"?/authority/:/precision/);if(paint.kind==="path")paint.regions.flatness=.001;expect(()=>job.result(identity)).toThrow();expect(ready.geometry).toEqual(before);}
 }finally{close(ready);}
});
test("a point query skips nodes its point cannot reach and agrees with independent bounds distance",()=>{
 const [x,y,r,b]=cull.bounds,box=new Box2(new Vector2(x,y),new Vector2(r,b));
 for(const row of cull.cases){const ready=scene(row.source),job=new PreparedScenePickJob(identity,{kind:"point",point:[row.point[0]!,row.point[1]!],tolerance:row.tolerance,requiredFlatness:.001},256);let work=0;
  try{while(true){const progress=job.advance(ready,identity,1);work=progress.work;if(progress.done)break;}expect(job.result(identity).map(index=>ready.plan.nodes.at(index)!.id),row.name).toEqual(row.expected);
   expect(box.distanceToPoint(new Vector2(row.point[0],row.point[1]))>row.tolerance,row.name).toBe(row.culled);if(row.culled)expect(work,row.name).toBe(ready.plan.nodes.length+2);}finally{close(ready);}
 }
});
test("a clipping mask neither picks nor bounds what it clips away, as an SVG clip path paints it",async()=>{
 const masked=drawingArtifactFixture(prepareRows.find(row=>row.name==="clipping mask group")!.document) as any,ready=scene(vectorRows[0]!.name,layers=>{layers.splice(0,layers.length,...masked.layers);});
 const pixels=await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10" viewBox="0 0 2 1"><clipPath id="m"><rect width="1" height="1"/></clipPath><rect width="2" height="1" fill="red" clip-path="url(#m)"/></svg>')).ensureAlpha().raw().toBuffer();
 const ids=(query:PreparedScenePick)=>{const job=new PreparedScenePickJob(identity,query,256);while(!job.advance(ready,identity,1).done){}return job.result(identity).map(index=>ready.plan.nodes.at(index)!.id);};
 try{
  for(const x of [0.5,1.5])expect(ids(pick({kind:"point",point:[x,0.5],tolerance:0,requiredFlatness:.001})),String(x)).toEqual(pixels[(5*20+x*10)*4+3]!>127?["content"]:[]);
  expect(ids(pick({kind:"rectangle",start:[1.2,0.2],end:[1.8,0.8],crossing:true}))).toEqual([]);
  expect(preparedSelectionBounds(ready,["group"])).toEqual([0,0,1,1]);
  expect(preparedSelectionBounds(ready,["content"])).toEqual([0,0,1,1]);
 }finally{close(ready);}
});

test("inactive mattes exclude picks and selection bounds",async()=>{
 const base=scene("group full affine");try{for(const row of inactiveMatte.cases){const source=base.plan.nodes.at(1)!,group={id:"g",opacity:1,blendMode:"normal"},mask={id:"g#mask",opacity:1,blendMode:"maskAlpha"},body={...source,id:"body",groups:[group],sourcePath:[0]},matte={...source,id:"matte",groups:[group,mask],sourcePath:[1],visible:row.visible,opacity:row.opacity},nodes=[body,matte,...("extraVisible" in row&&row.extraVisible?[{...matte,id:"matte2",sourcePath:[2],visible:true,opacity:1}]:[])],plan={...base.plan,nodes},ready={...base,plan,geometry:nodes.map(()=>base.geometry[1]!)} as PreparedScene,expected=row.expected[3]>0;
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><defs><mask id="m" mask-type="alpha"><rect width="8" height="8" fill="white" opacity="${row.visible?row.opacity:0}"/>${expected?'<rect width="8" height="8" fill="white"/>':''}</mask></defs><rect width="8" height="8" fill="red" mask="url(#m)"/></svg>`,pixels=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();expect(pixels[3]!>0).toBe(expected);
  for(const grant of [1,7,4096])for(const query of [{kind:"point",point:[24,35],tolerance:0,requiredFlatness:.001},{kind:"rectangle",start:[21,33],end:[28,38],crossing:false},{kind:"rectangle",start:[21,33],end:[28,38],crossing:true},{kind:"lasso",points:[[21,33],[28,33],[28,38],[21,38]]}] as PreparedScenePick[]){const job=new PreparedScenePickJob(identity,query,256);while(!job.advance(ready,identity,grant).done){}expect(job.result(identity).map(i=>ready.plan.nodes.at(i)!.id),row.name).toEqual(expected?["body"]:[]);}
  const bounds=expected?[22,34,27,37]:null;expect(preparedSelectionBounds(ready,["body"]),row.name).toEqual(bounds);expect(preparedSceneSelectionBounds(plan,["body"]),row.name).toEqual(bounds);expect(preparedSceneBounds({width:8,height:8},preparedSceneNodes(plan)),row.name).toEqual(expected?[0,0,27,37]:[0,0,8,8]);
 }}finally{close(base);}
});

test("a matte clipped by its own nested mask contributes only visible coverage",async()=>{
 const ready=scene("rectangle",layers=>layers.splice(0,layers.length,...drawingLayersFixture(nestedMatte.layers)));
 try{
  const {data,info}=await sharp(Buffer.from(nestedMatte.oracle)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  for(const sample of nestedMatte.points){
   const [x,y]=sample.point;
   expect(data[(Math.floor(y!)*info.width+Math.floor(x!))*4+3]!>127).toBe(sample.hit);
   for(const grant of [1,7,4096]){
    const query=new PreparedScenePickJob(identity,pick({kind:"point",point:sample.point,tolerance:0,requiredFlatness:identity.flatness}),256);
    while(!query.advance(ready,identity,grant).done){}
    expect(query.result(identity).map(index=>ready.plan.nodes.at(index)!.id)).toEqual(sample.hit?["content"]:[]);
   }
  }
  expect(preparedSelectionBounds(ready,["content"])).toEqual(nestedMatte.bounds);
  expect(preparedSceneSelectionBounds(ready.plan,["content"])).toEqual(nestedMatte.bounds);
  expect(preparedSceneBounds({width:1,height:1},preparedSceneNodes(ready.plan))).toEqual(nestedMatte.bounds);
 }finally{close(ready);}
});

test("masked crossing drags pick only intersections of paint and matte coverage",async()=>{
 for(const specimen of maskedCrossing){
  const sceneUnderTest=scene("rectangle",layers=>layers.splice(0,layers.length,...drawingLayersFixture(specimen.layers)));
  try{
   const {data,info}=await sharp(Buffer.from(specimen.oracle)).resize(48,48).ensureAlpha().raw().toBuffer({resolveWithObject:true});
   const scale=info.width/12;
   for(const sample of specimen.rectangles){
    const [left,top]=sample.start as [number,number], [right,bottom]=sample.end as [number,number];
    let painted=false;
    for(let y=top*scale;y<bottom*scale;y++)for(let x=left*scale;x<right*scale;x++)painted ||= data[(y*info.width+x)*4+3]!>127;
    expect(painted,specimen.name).toBe(sample.hit);
    for(const grant of [1,7,4096]){
     const job=new PreparedScenePickJob(identity,pick({kind:"rectangle",start:sample.start,end:sample.end,crossing:true}),256);
     while(!job.advance(sceneUnderTest,identity,grant).done){}
     expect(job.result(identity).map(index=>sceneUnderTest.plan.nodes.at(index)!.id),specimen.name).toEqual(sample.hit?["content"]:[]);
    }
   }
  }finally{close(sceneUnderTest);}
 }
});

test("masked crossing can be cancelled during contour intersection work",()=>{
 const specimen=maskedCrossing.at(-1)!;
 const ready=scene("rectangle",layers=>layers.splice(0,layers.length,...drawingLayersFixture(specimen.layers)));
 try{
  const sample=specimen.rectangles[0]!,selection=pick({kind:"rectangle",start:sample.start,end:sample.end,crossing:true});
  for(const kind of ["cancel","source"] as const){
   const work=new PreparedScenePickJob(identity,selection,256);
   while(work.advance(ready,identity,1).phase!=="paint"){}
   expect(work.advance(ready,identity,3).done).toBe(false);
   expect(()=>work.result(identity)).toThrow(/incomplete/);
   if(kind==="cancel"){
    work.cancel();
    expect(()=>work.advance(ready,identity,7)).toThrow(/cancelled/);
   }else{
    expect(()=>work.advance({...ready},identity,7)).toThrow(/cache entry changed/);
   }
  }
 }finally{close(ready);}
});

test("masked enclosing rectangles contain all and some visible paint",async()=>{
 for(const specimen of maskedEnclosing){
  const sceneUnderTest=scene("rectangle",layers=>layers.splice(0,layers.length,...drawingLayersFixture(specimen.layers)));
  try{
   const {data,info}=await sharp(Buffer.from(specimen.oracle)).resize(48,48).ensureAlpha().raw().toBuffer({resolveWithObject:true});
   const scale=info.width/12;
   for(const sample of specimen.rectangles){
    const [left,top]=sample.start as [number,number], [right,bottom]=sample.end as [number,number];
    let inside=false,outside=false;
    for(let y=0;y<info.height;y++)for(let x=0;x<info.width;x++){
     if(data[(y*info.width+x)*4+3]!<=127)continue;
     if(x>=left*scale&&x<right*scale&&y>=top*scale&&y<bottom*scale)inside=true;
     else outside=true;
    }
    expect(inside&&!outside,specimen.name).toBe(sample.hit);
    for(const grant of [1,7,4096]){
     const job=new PreparedScenePickJob(identity,pick({kind:"rectangle",start:sample.start,end:sample.end,crossing:false}),256);
     while(!job.advance(sceneUnderTest,identity,grant).done){}
     expect(job.result(identity).map(index=>sceneUnderTest.plan.nodes.at(index)!.id),specimen.name).toEqual(sample.hit?["content"]:[]);
    }
   }
  }finally{close(sceneUnderTest);}
 }
});

test("masked lasso enclosure follows visible paint and nested matte boundaries",async()=>{
 for(const row of maskedLasso){
  const specimen=row.source==="nested"?nestedMatte:maskedEnclosing.find(item=>item.name===row.source)!;
  const ready=scene("rectangle",layers=>layers.splice(0,layers.length,...drawingLayersFixture(specimen.layers)));
  try{
   const {data,info}=await sharp(Buffer.from(specimen.oracle)).resize(120,120).ensureAlpha().raw().toBuffer({resolveWithObject:true});
   const polygon=row.points.map(point=>point.join(",")).join(" "),mask=await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120" viewBox="0 0 '+(row.source==="nested"?10:12)+' '+(row.source==="nested"?10:12)+'"><polygon points="'+polygon+'" fill="white" fill-rule="evenodd"/></svg>')).ensureAlpha().raw().toBuffer();
   let inside=false,outside=false;for(let i=3;i<data.length;i+=4)if(data[i]!>127){if(mask[i]!>127)inside=true;else outside=true;}
   expect(inside&&!outside,row.name).toBe(row.hit);
   for(const grant of [1,7,4096]){const job=new PreparedScenePickJob(identity,pick({kind:"lasso",points:row.points}),256);while(!job.advance(ready,identity,grant).done){}expect(job.result(identity).map(index=>ready.plan.nodes.at(index)!.id),row.name).toEqual(row.hit?["content"]:[]);}
  }finally{close(ready);}
 }
});

test("masked lasso arrangement remains private and cancellable during boundary work",()=>{
 const specimen=maskedEnclosing[0]!,ready=scene("rectangle",layers=>layers.splice(0,layers.length,...drawingLayersFixture(specimen.layers))),before=structuredClone(ready.geometry),selection=pick({kind:"lasso",points:[[-1,-1],[3,-1],[3,3],[-1,3]]});
 try{for(const action of ["cancel","source","precision"] as const){
  const job=new PreparedScenePickJob(identity,selection,256);while(job.advance(ready,identity,1).phase!=="paint"){}
  const progress=job.advance(ready,identity,20);expect(progress.done).toBe(false);expect(()=>job.result(identity)).toThrow(/incomplete/);
  const index=Array.from({length:ready.plan.nodes.length},(_,at)=>ready.plan.nodes.at(at)!.id).indexOf("content"),paint=ready.geometry[index]!.paint;
  if(action==="cancel")job.cancel();
  if(action==="precision"&&paint.kind==="path")paint.regions.flatness=.002;
  expect(()=>job.advance(action==="source"?{...ready}:ready,identity,1)).toThrow(action==="cancel"?/cancel/:action==="source"?/cache entry changed/:/precision/);
  if(action==="precision"&&paint.kind==="path")paint.regions.flatness=.001;
  expect(()=>job.result(identity)).toThrow();expect(ready.geometry).toEqual(before);
 }}finally{close(ready);}
});

test("solid matte channels govern prepared picks and visible extents",async()=>{
 const fixture=(await import("./matte-paint.json")).default;
 for(const row of fixture.cases){
  const layers=structuredClone(fixture.layers);
  layers[0]!.attributes.compositing.mask.mode=row.mode;
  layers[0]!.children[1]!.attributes.fill.color=row.color;
  const ready=scene("rectangle",current=>current.splice(0,current.length,...drawingLayersFixture(layers)));
  try{
   const pixels=await sharp(Buffer.from(row.oracle)).ensureAlpha().raw().toBuffer();
   expect(pixels[(4*12+4)*4+3]!>127,row.name).toBe(row.hit);
   for(const selection of [{kind:"point",point:[4,4],tolerance:0,requiredFlatness:.001},{kind:"rectangle",start:[-1,-1],end:[10,10],crossing:true},{kind:"rectangle",start:[-1,-1],end:[10,10],crossing:false}]){
    const query=new PreparedScenePickJob(identity,pick(selection),256);
    while(!query.advance(ready,identity,7).done){}
    expect(query.result(identity).map(index=>ready.plan.nodes.at(index)!.id),row.name).toEqual(row.hit?["content"]:[]);
   }
   expect(preparedSelectionBounds(ready,["content"]),row.name).toEqual(row.hit?[2,2,8,8]:null);
   expect(preparedSceneSelectionBounds(ready.plan,["content"]),row.name).toEqual(row.hit?[2,2,8,8]:null);
   expect(preparedSceneBounds({width:1,height:1},preparedSceneNodes(ready.plan)),row.name).toEqual(row.hit?[0,0,8,8]:[0,0,1,1]);
  }finally{close(ready);}
 }
});
