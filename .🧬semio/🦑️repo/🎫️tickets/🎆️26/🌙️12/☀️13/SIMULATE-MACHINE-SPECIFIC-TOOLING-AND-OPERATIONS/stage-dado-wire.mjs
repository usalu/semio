import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fields=["radius","width","exposure","remainingWeb","travel"];
const fixture=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/dado-contract.json","utf8"));
const {radius,width,exposure,remainingWeb,travel}=fixture.tool;
const measure={measure:"dadoCut",radius,width,exposure,remainingWeb,travel,feed:fixture.tests[0].feed,fence:fixture.tests[0].fence};
const recipe={recipe:"dadoCut",radius:"stackRadius",width:"stackWidth",exposure:"exposure",remainingWeb:"remainingWeb",travel:"travel"};
const edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
for(const [file,projections] of [
 ["🔣️.json",[["$defs","Process3dMeasure","oneOf"],["$defs","Process3dMeasureRecipe","oneOf"]]],
 ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",[["properties","step","properties","measure","oneOf"]]],
 ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",[["properties","newMeasure","oneOf"]]],
]){
 const path=root+file,before=await readFile(path,"utf8");let after=before;
 for(const at of projections){
  const isRecipe=at.includes("Process3dMeasureRecipe"), key=isRecipe?"recipe":"measure",list=j=>at.reduce((v,k)=>v[k],j);
  assert(!list(JSON.parse(after)).some(v=>v.properties[key].const==="dadoCut"));
  const properties={[key]:{const:"dadoCut"},...Object.fromEntries(fields.map(k=>[k,isRecipe?{type:"string",minLength:1}:{type:"number",exclusiveMinimum:0}])),
   ...(isRecipe?{}:{feed:{type:"array",items:{type:"number"},minItems:2,maxItems:2},fence:{type:"number"}})};
  after=applyEdits(after,modify(after,[...at,-1],{type:"object",properties,required:Object.keys(properties),additionalProperties:false},{isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
  const decoded=JSON.parse(after),accepts=new Ajv({strict:false,strictNumbers:true}).compile({oneOf:list(decoded),$defs:decoded.$defs});
  assert(accepts(isRecipe?recipe:measure),JSON.stringify(accepts.errors));
  if(isRecipe) assert(!accepts({...recipe,radius:""}));
  else for(const bad of [{...measure,radius:0},{...measure,feed:[0]},{...measure,feed:[0,Infinity]},{...measure,fence:NaN},{...measure,pose:{}}])assert(!accepts(bad));
 }
 edits.push([path,before,after]);
}
for(const parent of ["","📸️snapshot/"]){
 const gp=root+parent+"🔗️.graphql",pp=root+parent+"🛰️.proto",graph=await readFile(gp,"utf8"),proto=await readFile(pp,"utf8");
 let ga=graph,pa=proto;
 for(const [kind,tag,sample] of [["Measure",20,measure],["MeasureRecipe",23,recipe]]){
  const isRecipe=kind==="MeasureRecipe",union="Process3d"+kind,name=union+"DadoCut",key=isRecipe?"recipe":"measure";
  const line=ga.split("\n").find(l=>l.startsWith("union "+union+" = "));
  ga=once(ga,line,line+" | "+name);
  ga+="\ntype "+name+" { "+key+": String! "+fields.map(k=>k+": "+(isRecipe?"String":"Binary64Word")+"!").join(" ")+(isRecipe?"":" feed: [Binary64Word!]! fence: Binary64Word!")+" }\n";
  const anchor=pa.split("\n").find(l=>l.includes(union+"TwistDrill twist_drill ="));
  pa=once(pa,anchor,anchor+"\n    "+name+" dado_cut = "+tag+";");
  const snake=k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
  pa+="\nmessage "+name+" { "+fields.map((k,i)=>(isRecipe?"string ":"double ")+snake(k)+" = "+(i+1)+";").join(" ")+(isRecipe?"":" repeated double feed = 6; double fence = 7;")+" }\n";
  assert(parseGraphQL(ga).definitions.some(d=>d.name?.value===name));
  const parsed=protobuf.parse(pa),type=parsed.root.lookupType(parsed.package+"."+union);
  assert.equal(type.fields.dadoCut.id,tag);
  const payload={dadoCut:Object.fromEntries([...fields,...(isRecipe?[]:["feed","fence"])].map(k=>[k,sample[k]]))};
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
 }
 edits.push([gp,graph,ga],[pp,proto,pa]);
}
const tp=root+"📸️snapshot/🟦️.ts",ts=await readFile(tp,"utf8");let ta=ts;
for(const [name,isRecipe] of [["Process3dMeasure",false],["Process3dMeasureRecipe",true]]){
 const key=isRecipe?"recipe":"measure",discriminant=key+':"dadoCut"',line=ta.split("\n").find(l=>l.startsWith("export type "+name+"="));
 ta=once(ta,line,line.slice(0,-1)+"|{"+discriminant+";"+fields.map(k=>k+":"+(isRecipe?"string":"Binary64")).join(";")+(isRecipe?"":";feed:[Binary64,Binary64];fence:Binary64")+"};");
 if(isRecipe){
  const a='default:throw Error("Process3d unknown recipe")',args=fields.map(k=>k+":processText(r."+k+")").join(",");
  ta=once(ta,a,'case"dadoCut":return{'+discriminant+','+args+'};'+a);
 }else{
  const a='const pose=parseProcess3dPose(r.pose);switch(r.measure)';
  const dims=fields.map(k=>k+":parseBinary64(r."+k+")").join(",");
  const branch='if(r.measure==="dadoCut"){const d={'+dims+'},raw=processArray(r.feed);if(raw.length!==2)throw Error("Invalid dado feed");const feed:[Binary64,Binary64]=[parseBinary64(raw[0]),parseBinary64(raw[1])],fence=parseBinary64(r.fence);if(Object.hasOwn(r,"pose")||!Object.values(d).map(binary64Value).every(v=>Number.isFinite(v)&&v>0)||![...feed,fence].map(binary64Value).every(Number.isFinite)||binary64Value(feed[0])>=binary64Value(feed[1]))throw Error("Invalid dado cut");return{measure:"dadoCut",...d,feed,fence};}';
  ta=once(ta,a,branch+a);
 }
}
edits.push([tp,ts,ta]);
const scalar=import.meta.resolve("@semio-tech/framework/value/ieee754"),source=new Bun.Transpiler({loader:"ts"}).transformSync(ta.replaceAll("@semio-tech/framework/value/ieee754",scalar));
const projected=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const native={measure:"dadoCut",...Object.fromEntries(fields.map(k=>[k,binary64(measure[k])])),feed:measure.feed.map(binary64),fence:binary64(measure.fence)};
assert.deepEqual(projected.parseProcess3dMeasure(native),native);
assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe),recipe);
assert.throws(()=>projected.parseProcess3dMeasure({...native,feed:[binary64(0)]}));
assert.throws(()=>projected.parseProcess3dMeasure({...native,width:binary64(0)}));
assert.throws(()=>projected.parseProcess3dMeasure({...native,pose:{}}));
if(Bun.argv.includes("--apply")){ const {writeFile}=await import("node:fs/promises"); for(const [path,before,after] of edits){assert.equal(await readFile(path,"utf8"),before,path);await writeFile(path,after);} }
console.log("Dado wire prospective JSON, GraphQL, protobuf and TS validated across "+edits.length+" projections; no production writes.");
