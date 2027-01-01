/** 🔄 Guarded source-backed right-handed quarter turns for repeated IFC textures. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {candidateUpdates} from "./ifc-standalone-r370-portable";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/texture-compose.ts");
let source=candidateUpdates.get(path)!;
assert.equal(createHash("sha256").update(source).digest("hex"),"46207b1072203606e89483c5ee37be8dc64f97726fb5a39f9c0e2e8923abfe4a");
const replace=(before:string,after:string)=>{assert.equal(source.split(before).length,2,before);source=source.replace(before,()=>after)};
replace("type OwnedTextureScales=ReadonlyMap<bigint,number>;","type OwnedTextureScales=ReadonlyMap<bigint,{scale:number;turn:number}>;");
replace("function sourceTextureScale(candidate:TextureTransformCandidate,records:ReadonlyMap<bigint,TransformRecord>,allowRepeat:boolean):number|undefined{","function sourceTextureScale(candidate:TextureTransformCandidate,records:ReadonlyMap<bigint,TransformRecord>,allowRepeat:boolean):{scale:number;turn:number}|undefined{");
replace("const result=new Map<bigint,number>();","const result=new Map<bigint,{scale:number;turn:number}>();");
replace("origin:bigint;scale:number};","origin:bigint;scale:number;turn:number};");
replace(` if(!matching(x,"IFCDIRECTION",1,0,true)||!matching(y,"IFCDIRECTION",0,1,true)||
    !matching(origin,"IFCCARTESIANPOINT",0,0))return;`,` let turn=0;
 if(!matching(x,"IFCDIRECTION",1,0,true)||!matching(y,"IFCDIRECTION",0,1,true)){
  if(matching(x,"IFCDIRECTION",0,1)&&matching(y,"IFCDIRECTION",-1,0))turn=1;
  else if(matching(x,"IFCDIRECTION",-1,0)&&matching(y,"IFCDIRECTION",0,-1))turn=2;
  else if(matching(x,"IFCDIRECTION",0,-1)&&matching(y,"IFCDIRECTION",1,0))turn=3;
  else return;
 }
 if(!matching(origin,"IFCCARTESIANPOINT",0,0))return;`);
replace("origin:origin.value,scale:factor};","origin:origin.value,scale:factor,turn};");
replace(" const vector=(id:bigint,name:string,x:0|1,y:0|1)=>{"," const exact=(token:string,value:number)=>value===-1?token.startsWith(\"-\")&&identityDecimal(token.slice(1),1):identityDecimal(token,value as 0|1);\n const vector=(id:bigint,name:string,x:number,y:number)=>{");
replace("identityDecimal(raw.tokens[0]!,x)&&identityDecimal(raw.tokens[1]!,y)","exact(raw.tokens[0]!,x)&&exact(raw.tokens[1]!,y)");
replace(` if(!matches(x,candidate.axis1)||!matches(y,candidate.axis2)||!matches(origin,candidate.origin)||
    candidate.axis1!==undefined&&!vector(candidate.axis1,"IFCDIRECTION",1,0)||
    candidate.axis2!==undefined&&!vector(candidate.axis2,"IFCDIRECTION",0,1)||
    !vector(candidate.origin,"IFCCARTESIANPOINT",0,0))return;`,` const directions=[[1,0,0,1],[0,1,-1,0],[-1,0,0,-1],[0,-1,1,0]][candidate.turn]!;
 if(!matches(x,candidate.axis1)||!matches(y,candidate.axis2)||!matches(origin,candidate.origin)||
    candidate.turn!==0&&(candidate.axis1===undefined||candidate.axis2===undefined)||
    candidate.axis1!==undefined&&!vector(candidate.axis1,"IFCDIRECTION",directions[0]!,directions[1]!)||
    candidate.axis2!==undefined&&!vector(candidate.axis2,"IFCDIRECTION",directions[2]!,directions[3]!)||
    !vector(candidate.origin,"IFCCARTESIANPOINT",0,0))return;`);
replace(" if(factor===candidate.scale&&(factor===1||allowRepeat))return factor;"," if(factor===candidate.scale&&(factor===1&&candidate.turn===0||allowRepeat))return {scale:factor,turn:candidate.turn};");
replace(" const authoredScale=uv.artifact.transformId===undefined?1:scales.get(uv.artifact.transformId)??false;"," const authored=uv.artifact.transformId===undefined?{scale:1,turn:0}:scales.get(uv.artifact.transformId)??false;\n const authoredScale=authored===false?false:authored.scale,turn=authored===false?0:authored.turn;");
replace(" if(authoredScale!==1&&(!pixels.artifact.repeatS||!pixels.artifact.repeatT))"," if((authoredScale!==1||turn!==0)&&(!pixels.artifact.repeatS||!pixels.artifact.repeatT))");
replace("cornerUV.push([value[0]*authoredScale,value[1]*authoredScale]);","const u=value[0]*authoredScale,v=value[1]*authoredScale;cornerUV.push(turn===1?[-v,u]:turn===2?[-u,-v]:turn===3?[v,-u]:[u,v]);");
replace("...authoredScale===1?{}:{repeatBoth:true}","...authoredScale===1&&turn===0?{}:{repeatBoth:true}");
export const quarterTurnTextureUpdates=new Map(candidateUpdates);quarterTurnTextureUpdates.set(path,source);
export {path as quarterTurnSourcePath};
