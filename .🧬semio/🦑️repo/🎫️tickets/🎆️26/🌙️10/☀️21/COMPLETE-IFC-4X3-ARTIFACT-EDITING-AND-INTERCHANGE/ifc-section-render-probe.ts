import {resolve} from "node:path";
import {createHash} from "node:crypto";
const p=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts");
const {drawPreview}=await import(p),source=await Bun.file(p).text(),n=20000;
const positions=[[0,0,1],[1,0,1],[0,1,1]],indices=Array.from({length:n*3},(_,i)=>i%3),mesh={positions,indices};
const noop=()=>{},context={miterLimit:10,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,fill:noop,stroke:noop};
const frame={pixelRatio:1,width:1000,height:1000,wireframe:false,selected:"",identify:()=>undefined,view:{meshes:[mesh],center:[0,0,0],radius:1},camera:{yaw:.7,pitch:.5,zoom:1,panX:0,panY:0}};
function run(section:any){const start=performance.now(),it=drawPreview(context as any,{...frame,section} as any,true);let r;do{r=it.next()}while(!r.done);const ms=performance.now()-start;return {ms,count:r.value.length,digest:createHash("sha256").update(JSON.stringify(r.value.map((x:any)=>x.points))).digest("hex")};}
for(let i=0;i<2;i++){run(undefined);run({axis:"z",side:"positive",offset:0});}
const plain=[],section=[];for(let i=0;i<5;i++){plain.push(run(undefined));section.push(run({axis:"z",side:"positive",offset:0}));}
const median=(x:any[])=>x.map(y=>y.ms).sort((a,b)=>a-b)[2];console.log(JSON.stringify({version:1,sourceSha256:createHash("sha256").update(source).digest("hex"),triangles:n,plainMedianMs:median(plain),sectionMedianMs:median(section),plain:plain.map(x=>x.ms),section:section.map(x=>x.ms),sameCount:plain.every(x=>x.count===n)&&section.every(x=>x.count===n),sameProjectedFaces:plain.every(x=>x.digest===plain[0].digest)&&section.every(x=>x.digest===plain[0].digest)}));
