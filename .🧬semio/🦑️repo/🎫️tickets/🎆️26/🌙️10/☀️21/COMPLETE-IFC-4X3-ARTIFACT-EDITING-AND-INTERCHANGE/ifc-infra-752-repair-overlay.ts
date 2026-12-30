import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io');
export const geometryFile=resolve(root,'geometry.ts'),triangulatedFile=resolve(root,'geometry/triangulated.ts');
export const pins=new Map([[geometryFile,'f2412e0c15adb1bc9dde37de7ea89347f64bbf10458841e25c27518f97c5866f'],[triangulatedFile,'84cb1bc65e05e2bc60217d728a0c201c8529921f8b63f7868942e727c0dec129']]);
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Terrain repair anchor: '+a.slice(0,100));return input.replace(a,b);}
export function repairTriangulatedSource(input:string){
 input=replace(input,'private readonly closed:boolean;private readonly world:IfcMatrix;','private readonly closed:boolean;private readonly unknownClosure:boolean;private readonly world:IfcMatrix;');
 input=replace(input,'closed:boolean,world:IfcMatrix,scale:number){this.rows=rows;','closed:boolean,unknownClosure:boolean,world:IfcMatrix,scale:number){this.unknownClosure=unknownClosure;this.rows=rows;');
 input=replace(input,"closed.kind==='enum'&&closed.value==='T',world,scale);","closed.kind==='enum'&&closed.value==='T',closed.kind==='unset',world,scale);");
 input=replace(input,'point:(index:number)=>SolidPoint,requireSolid=true):IfcIoSteps<void>{','point:(index:number)=>SolidPoint,requireSolid=true,forceSolid=false):IfcIoSteps<void>{');
 input=replace(input,'const solid=this.closed&&requireSolid;','const solid=forceSolid||this.closed&&requireSolid;');
 input=replace(input,' /** 🖼️ Preview validates each triangle without asserting the authored closed-solid claim. */',` /** 🧩 Repair only bounded exact integer-collinear seams with constant authored normals and a full solid proof. */
 *repairExactSeamsSteps():IfcIoSteps<{removed:number;split:number}|undefined>{
  if(!this.unknownClosure||this.indices.length/3>8192||!this.indices.length)return;
  type Candidate={index:number;raw:number;point:SolidPoint;normal?:SolidPoint};
  const rawPoint=(id:number)=>xyz(this.rows[id]!),normal=(raw:number)=>this.normals?xyz(this.normals[raw]!):undefined,key=(p:SolidPoint)=>p.join(','),equal=(a:SolidPoint|undefined,b:SolidPoint|undefined)=>!a&&!b||!!a&&!!b&&a.every((n,i)=>n===b[i]);
  const cross=(a:SolidPoint,b:SolidPoint,c:SolidPoint)=>{if(![...a,...b,...c].every(Number.isSafeInteger))return;const u=b.map((n,i)=>BigInt(n)-BigInt(a[i]!)),v=c.map((n,i)=>BigInt(n)-BigInt(a[i]!));return [u[1]!*v[2]!-u[2]!*v[1]!,u[2]!*v[0]!-u[0]!*v[2]!,u[0]!*v[1]!-u[1]!*v[0]!];};
  const zero=new Set<number>(),candidates=new Map<string,Candidate[]>();
  for(let at=0;at<this.indices.length;at+=3){yield;const ids=this.indices.slice(at,at+3),points=ids.map(rawPoint),v=cross(points[0]!,points[1]!,points[2]!);if(!v||v.some(x=>x!==0n))continue;if(new Set(points.map(key)).size!==3||zero.size>=16)return;zero.add(at/3);for(let i=0;i<3;i++){yield;const index=ids[i]!,raw=this.normalIndices?.[at+i]??index,candidate={index,raw,point:points[i]!,normal:normal(raw)},k=key(candidate.point),list=candidates.get(k)??[];if(!list.some(row=>row.index===index&&row.raw===raw))list.push(candidate);candidates.set(k,list);}}
  if(!zero.size)return;const next:number[]=[],nextNormals:number[]=[];let split=0;
  for(let at=0;at<this.indices.length;at+=3){yield;if(zero.has(at/3))continue;const ids=this.indices.slice(at,at+3),raws=this.normalIndices?.slice(at,at+3)??ids,points=ids.map(rawPoint);let chosen:{edge:number;parts:Candidate[]}|undefined;
   for(let edge=0;edge<3;edge++){yield;const a=points[edge]!,b=points[(edge+1)%3]!,parts:{candidate:Candidate;distance:bigint}[]=[];
    for(const variants of candidates.values()){yield;const p=variants[0]!.point,v=cross(a,b,p);if(!v||v.some(n=>n!==0n))continue;const d=b.map((n,i)=>BigInt(n)-BigInt(a[i]!)),q=p.map((n,i)=>BigInt(n)-BigInt(a[i]!)),length=d.reduce((s,n)=>s+n*n,0n),along=q.reduce((s,n,i)=>s+n*d[i]!,0n);if(!(along>0n&&along<length))continue;
     const wanted=normal(raws[0]!);if(!raws.every(raw=>equal(normal(raw),wanted)))return;const candidate=variants.find(row=>equal(row.normal,wanted));if(!candidate)return;parts.push({candidate,distance:along});}
    if(parts.length){if(chosen)return;parts.sort((a,b)=>a.distance<b.distance?-1:a.distance>b.distance?1:0);chosen={edge,parts:parts.map(row=>row.candidate)};}}
   if(!chosen){next.push(...ids);if(this.normalIndices)nextNormals.push(...raws);continue;}split++;const e=chosen.edge,apex=(e+2)%3;let left=ids[e]!,leftRaw=raws[e]!;for(const part of chosen.parts){yield;next.push(left,part.index,ids[apex]!);if(this.normalIndices)nextNormals.push(leftRaw,part.raw,raws[apex]!);left=part.index;leftRaw=part.raw;}next.push(left,ids[(e+1)%3]!,ids[apex]!);if(this.normalIndices)nextNormals.push(leftRaw,raws[(e+1)%3]!,raws[apex]!);if(next.length>this.indices.length)return;
  }
  if(!split||next.length>this.indices.length)return;
  try{yield* this.topologySteps(next.length/3,(at,corner)=>next[at*3+corner]!,index=>this.positions[index]!,true,true);}catch(error){if(error instanceof Error&&(error.message.startsWith('boolean-')||error instanceof IfcStepError&&error.code==='geometry.triangulation'))return;throw error;}
  this.indices.length=0;for(const index of next){yield;this.indices.push(index);}if(this.normalIndices){this.normalIndices.length=0;for(const index of nextNormals){yield;this.normalIndices.push(index);}}return{removed:zero.size,split};
 }
 /** 🖼️ Preview validates each triangle without asserting the authored closed-solid claim. */`);
 return input;
}
export function repairGeometrySource(input:string){return replace(input,"            await runIfcIoSteps(work.validationSteps(requireSolid),control,'triangulation-validation');\n            mesh=work.mesh();",`            try{await runIfcIoSteps(work.validationSteps(requireSolid),control,'triangulation-validation');}catch(error){
              scope.rethrowCallerFailure();if(!(error instanceof Error)||error.message!=='boolean-degenerate-triangle'||graph.textureMapsFor(item.id).next().value||graph.indexedColoursFor(item.id).next().value)throw error;
              const repaired=await runIfcIoSteps(work.repairExactSeamsSteps(),control,'triangulation-repair');if(!repaired)throw error;
              diagnostics.push({code:'geometry.repaired-triangulation',severity:'warning',message:\`Preview omitted \${repaired.removed} exact zero-area faces and split \${repaired.split} adjacent faces after manifold verification\`,entityIds:[product.id,item.id]});
            }
            mesh=work.mesh();`);}
export function register(){const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Terrain repair preimage changed: '+path);return source;};const sources=new Map([[geometryFile,repairGeometrySource(read(geometryFile))],[triangulatedFile,repairTriangulatedSource(read(triangulatedFile))]]);plugin({name:'infra-terrain-repair',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
