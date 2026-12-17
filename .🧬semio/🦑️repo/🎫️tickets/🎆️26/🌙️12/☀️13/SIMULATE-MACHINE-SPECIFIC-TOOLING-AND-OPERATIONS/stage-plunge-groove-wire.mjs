import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fields=["radius","kerf","depth","minWeb","travel"];
const fixture=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/plunge-groove-contract.json","utf8"));
const measure={measure:"plungeGroove",...fixture.tool,start:fixture.tests[0].start,end:fixture.tests[0].end};
const recipe={recipe:"plungeGroove",radius:"bladeRadius",kerf:"kerf",depth:"depth",minWeb:"minWeb",travel:"travel"};
const edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
for(const [file,projections] of [
 ["🔣️.json",[["$defs","Process3dMeasure","oneOf"],["$defs","Process3dMeasureRecipe","oneOf"]]],
 ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",[["properties","step","properties","measure","oneOf"]]],
 ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",[["properties","newMeasure","oneOf"]]],
]){
 const path=root+file,before=await readFile(path,"utf8");let after=before;
 for(const at of projections){
  const isRecipe=at.includes("Process3dMeasureRecipe"), key=isRecipe?"recipe":"measure",list=j=>at.reduce((v,k)=>v[k],j);
  assert(!list(JSON.parse(after)).some(v=>v.properties[key].const==="plungeGroove"));
  const triple={type:"array",items:{type:"number"},minItems:3,maxItems:3};
  const properties={[key]:{const:"plungeGroove"},...Object.fromEntries(fields.map(k=>[k,isRecipe?{type:"string",minLength:1}:{type:"number",exclusiveMinimum:0}])),...(isRecipe?{}:{start:triple,end:triple})};
  after=applyEdits(after,modify(after,[...at,-1],{type:"object",properties,required:Object.keys(properties),additionalProperties:false},{isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
  const decoded=JSON.parse(after),accepts=new Ajv({strict:false,strictNumbers:true}).compile({oneOf:list(decoded),$defs:decoded.$defs});
  assert(accepts(isRecipe?recipe:measure),JSON.stringify(accepts.errors));
  if(isRecipe) assert(!accepts({...recipe,radius:""}));
  else for(const bad of [{...measure,radius:0},{...measure,start:[0,1]},{...measure,end:[0,Infinity,1]},{...measure,pose:{}}])assert(!accepts(bad));
 }
 edits.push([path,before,after]);
}
for(const parent of ["","📸️snapshot/"]){
 const gp=root+parent+"🔗️.graphql",pp=root+parent+"🛰️.proto",graph=await readFile(gp,"utf8"),proto=await readFile(pp,"utf8");
 let ga=graph,pa=proto;
 for(const [kind,tag,sample] of [["Measure",21,measure],["MeasureRecipe",24,recipe]]){
  const isRecipe=kind==="MeasureRecipe",union="Process3d"+kind,name=union+"PlungeGroove",key=isRecipe?"recipe":"measure";
  const line=ga.split("\n").find(l=>l.startsWith("union "+union+" = "));
  ga=once(ga,line,line+" | "+name);
  ga+="\ntype "+name+" { "+key+": String! "+fields.map(k=>k+": "+(isRecipe?"String":"Binary64Word")+"!").join(" ")+(isRecipe?"":" start: [Binary64Word!]! end: [Binary64Word!]!")+" }\n";
  const anchor=pa.split("\n").find(l=>l.includes(union+"DadoCut dado_cut ="));
  pa=once(pa,anchor,anchor+"\n    "+name+" plunge_groove = "+tag+";");
  const snake=k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
  pa+="\nmessage "+name+" { "+fields.map((k,i)=>(isRecipe?"string ":"double ")+snake(k)+" = "+(i+1)+";").join(" ")+(isRecipe?"":" repeated double start = 6; repeated double end = 7;")+" }\n";
  assert(parseGraphQL(ga).definitions.some(d=>d.name?.value===name));
  const parsed=protobuf.parse(pa),type=parsed.root.lookupType(parsed.package+"."+union);assert.equal(type.fields.plungeGroove.id,tag);
  const payload={plungeGroove:Object.fromEntries([...fields,...(isRecipe?[]:["start","end"])].map(k=>[k,sample[k]]))};
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
 }
 edits.push([gp,graph,ga],[pp,proto,pa]);
}
const tp=root+"📸️snapshot/🟦️.ts",ts=await readFile(tp,"utf8");let ta=ts;
for(const [name,isRecipe] of [["Process3dMeasure",false],["Process3dMeasureRecipe",true]]){
 const key=isRecipe?"recipe":"measure",discriminant=key+':"plungeGroove"',line=ta.split("\n").find(l=>l.startsWith("export type "+name+"="));
 ta=once(ta,line,line.slice(0,-1)+"|{"+discriminant+";"+fields.map(k=>k+":"+(isRecipe?"string":"Binary64")).join(";")+(isRecipe?"":";start:[Binary64,Binary64,Binary64];end:[Binary64,Binary64,Binary64]")+"};");
 if(isRecipe){
  const a='default:throw Error("Process3d unknown recipe")',args=fields.map(k=>k+":processText(r."+k+")").join(",");
  ta=once(ta,a,'case"plungeGroove":return{'+discriminant+','+args+'};'+a);
 }else{
  const a='const pose=parseProcess3dPose(r.pose);switch(r.measure)',dims=fields.map(k=>k+":parseBinary64(r."+k+")").join(",");
  const branch='if(r.measure==="plungeGroove"){const d={'+dims+'},start=triple(r.start),end=triple(r.end);if(Object.hasOwn(r,"pose")||!Object.values(d).map(binary64Value).every(v=>Number.isFinite(v)&&v>0)||![...start,...end].map(binary64Value).every(Number.isFinite))throw Error("Invalid plunge groove");return{measure:"plungeGroove",...d,start,end};}';
  ta=once(ta,a,branch+a);
 }
}
edits.push([tp,ts,ta]);
const scalar=import.meta.resolve("@semio-tech/framework/value/ieee754"),source=new Bun.Transpiler({loader:"ts"}).transformSync(ta.replaceAll("@semio-tech/framework/value/ieee754",scalar));
const projected=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const native={measure:"plungeGroove",...Object.fromEntries(fields.map(k=>[k,binary64(measure[k])])),start:measure.start.map(binary64),end:measure.end.map(binary64)};
assert.deepEqual(projected.parseProcess3dMeasure(native),native);assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe),recipe);
assert.throws(()=>projected.parseProcess3dMeasure({...native,end:[binary64(0)]}));assert.throws(()=>projected.parseProcess3dMeasure({...native,kerf:binary64(0)}));assert.throws(()=>projected.parseProcess3dMeasure({...native,pose:{}}));
assert(!Bun.argv.includes("--apply"),"Dry-run only");
console.log("Plunge groove wire staged and verified in "+edits.length+" projections; no production writes.");

export const plannedEdits=edits;
