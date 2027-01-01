/** 🧰 Resolves optional outer tags from exact oriented IFC plane loops. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar} from "./ifc-r396-combined.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const previous="d171d94d67e056f05e864fc9f4dc4b59d4848be123b5fecd95b1722518999134";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 📐 Proves a unique positive outer loop when IFC omits its optional type marker. */
export async function implicitBoundsUpdates(){
 let source=await Bun.file(planar).text();
 assert.equal(hash(source),previous);
 const area=`    const area=(a:bigint,b:bigint,c:bigint)=>{
     const start=vertexAt(a);
     return inner(normal,cross(vector(start,vertexAt(b)),vector(start,vertexAt(c))));
    };`;
 source=once(source,`    const outer=bounds.filter(bound=>bound.name==="IFCFACEOUTERBOUND");
    if(outer.length!==1)return refuse("face-bound");
    const sharedEdges=new Set<bigint>();
    const ring=readRing(outer[0]!,sharedEdges),holes=bounds.filter(bound=>bound.name==="IFCFACEBOUND").map(bound=>readRing(bound,sharedEdges));
    const ids=new Set([...ring,...holes.flat()]);
    if(ids.size!==ring.length+holes.reduce((sum,hole)=>sum+hole.length,0))return refuse("face-bound");`,`    const marked=bounds.filter(bound=>bound.name==="IFCFACEOUTERBOUND");
    if(marked.length>1)return refuse("face-bound");
    const ordered=marked.length?[marked[0]!,...bounds.filter(bound=>bound!==marked[0])]:bounds;
    const sharedEdges=new Set<bigint>(),rings=ordered.map(bound=>readRing(bound,sharedEdges));
    const all=rings.flat(),ids=new Set(all);
    if(ids.size!==all.length)return refuse("face-bound");`);
 source=once(source,area+"\n    let remainder=0n;\n    for(let i=1;i<ring.length-1;i++)remainder+=area(ring[0]!,ring[i]!,ring[i+1]!);","");
 source=once(source,"    let convex=true;",area+`
    const signedArea=(loop:bigint[])=>{
     let sum=0n;
     for(let i=1;i<loop.length-1;i++)sum+=area(loop[0]!,loop[i]!,loop[i+1]!);
     return sum;
    };
    let outer=0;
    if(!marked.length&&rings.length>1){
     const positive=rings.map(signedArea).flatMap((value,index)=>value>0n?[index]:[]);
     if(positive.length!==1)return refuse("face-bound");
     outer=positive[0]!;
    }
    const ring=rings[outer]!,holes=rings.filter((_,index)=>index!==outer);
    let remainder=signedArea(ring);
    let convex=true;`);
 return new Map([[planar,source]]);
}

if(import.meta.main){
 const updates=await implicitBoundsUpdates(),root=dirname(app),source=updates.get(planar)!;
 const plan=[{file:relative(process.cwd(),planar),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-implicit-planar-bounds",updates,plan,planFile:"ifc-standalone-r398-plan.json"});
}
