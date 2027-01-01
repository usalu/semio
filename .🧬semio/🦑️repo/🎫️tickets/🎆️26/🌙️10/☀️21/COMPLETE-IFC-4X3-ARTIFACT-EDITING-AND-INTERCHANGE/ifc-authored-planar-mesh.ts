/** 🟦 Returns an exact axis-aligned planar diagnostic face mesh. */
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {certifyAuthoredRectangle} from "./ifc-authored-rectangle.ts";
const unit=10n**16n;
const decimal=(s:string)=>{const m=/^([+-]?)([0-9]{1,32})(?:\.([0-9]{0,16}))?$/.exec(s.trim());if(!m)throw Error("mesh.decimal");const n=BigInt(m[2]!)*unit+BigInt((m[3]??"").padEnd(16,"0"));return m[1]==="-"?-n:n};
const id=(v:any):bigint=>{if(v?.kind!=="reference")throw Error("mesh.reference");return v.value};
const list=(v:any,n:number):any[]=>{if(v?.kind!=="aggregate"||v.value.length!==n)throw Error("mesh.list");return v.value};
/** 📐 Certifies exact planar straight boundaries before generating two face triangles. */
export async function authoredPlanarMesh(source:string,options:{face:bigint;axis:number;transverse:number;plane:number;signal?:AbortSignal}){
 const {face,axis,transverse,plane,signal}=options;if(new Set([axis,transverse,plane]).size!==3||![axis,transverse,plane].every(v=>Number.isInteger(v)&&v>=0&&v<3))throw Error("mesh.axes");
 const proof=await certifyAuthoredRectangle(source,{face,axis,transverse,signal}) as Awaited<ReturnType<typeof certifyAuthoredRectangle>>&{derivativeSign?:number;separationSign?:number};
 if(![1,-1].includes(proof.derivativeSign!)||![1,-1].includes(proof.separationSign!))throw Error("mesh.signs");
 const snapshot=await parseIfc4x3Step(source,{signal,batchSize:128,maxEntities:4096}),graph=new Map(snapshot.entities.map(e=>[e.id,e])),faceEntity=graph.get(face),surface=graph.get(proof.surface);if(!faceEntity||!surface)throw Error("mesh.source");
 const net=list(surface.args[2],4).map(row=>list(row,2).map(id)),points=new Map<bigint,bigint[]>();
 const lines=source.split(/\r?\n/),start=lines.findIndex(line=>line.trim().toUpperCase()==="DATA;"),end=lines.findIndex((line,i)=>i>start&&line.trim().toUpperCase()==="ENDSEC;");if(start<0||end<0)throw Error("mesh.source");
 for(const line of lines.slice(start+1,end)){const m=/^\s*#([0-9]+)\s*=\s*IFCCARTESIANPOINT\s*\(\s*\(([^()]*)\)\s*\)\s*;\s*$/i.exec(line);if(!m)continue;const values=m[2]!.split(",");if(values.length===3)points.set(BigInt(m[1]!),values.map(decimal))}
 const p=net.map(row=>row.map(k=>{const value=points.get(k);if(!value)throw Error("mesh.point");return value}));
 const x=p[0]![0]![plane];for(let i=0;i<4;i++)for(let j=0;j<2;j++){if(p[i]![j]![plane]!==x||p[i]![j]![transverse]!==p[0]![j]![transverse])throw Error("mesh.curved");}
 const corners=[p[0]![0]!,p[0]![1]!,p[3]![1]!,p[3]![0]!],vertices=corners.map(v=>v.map(n=>{if(n%unit!==0n)throw Error("mesh.integer");const i=n/unit;if(i>BigInt(Number.MAX_SAFE_INTEGER)||i<BigInt(Number.MIN_SAFE_INTEGER))throw Error("mesh.integer");return Number(i)}) as [number,number,number]);
 const same=faceEntity.args[2]?.kind==="enum"&&faceEntity.args[2].value==="T";const triangles=same?[[0,3,2],[0,2,1]]:[[0,2,3],[0,1,2]];
 const u=[0,0,0],v=[0,0,0];u[axis]=proof.derivativeSign!;v[transverse]=proof.separationSign!;const normal:[number,number,number]=[(u[1]!*v[2]!-u[2]!*v[1]!)*(same?1:-1),(u[2]!*v[0]!-u[0]!*v[2]!)*(same?1:-1),(u[0]!*v[1]!-u[1]!*v[0]!)*(same?1:-1)];
 for(let i=0;i<3;i++)if(normal[i]===0)normal[i]=0;signal?.throwIfAborted();return Object.freeze({status:"diagnostic-authored-planar-face" as const,sourceSha256:proof.sourceSha256,vertices,triangles,normal});
}
