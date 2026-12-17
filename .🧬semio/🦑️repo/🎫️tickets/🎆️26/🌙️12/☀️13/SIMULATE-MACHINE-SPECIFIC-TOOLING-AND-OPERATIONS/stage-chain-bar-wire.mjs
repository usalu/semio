import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fields=["kerf","barLength","maxCutDepth","barWidth","noseRadius","upperClearance","lowerClearance"];
const fixture=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/chain-saw-square-cut.json","utf8")),sample=fixture.cases.find(c=>c.id==="timber-pass");
const measure={measure:"chainBarCrosscut",family:"timber",...Object.fromEntries(fields.map(k=>[k,sample.tool[k]])),housing:sample.tool.housing,handle:sample.tool.handle,station:sample.station,feed:[sample.feed.start,sample.feed.end]};
const recipe={recipe:"chainBarCrosscut",family:"timber",...Object.fromEntries(fields.map(k=>[k,k])),housing:["housingX","housingY","housingZ"],handle:["handleX","handleY","handleZ"]};
const edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
for(const [file,projections] of [
 ["🔣️.json",[["$defs","Process3dMeasure","oneOf"],["$defs","Process3dMeasureRecipe","oneOf"]]],
 ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",[["properties","step","properties","measure","oneOf"]]],
 ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",[["properties","newMeasure","oneOf"]]],
]){
 const path=root+file,before=await readFile(path,"utf8");let after=before;
 for(const at of projections){
  const isRecipe=at.includes("Process3dMeasureRecipe"), key=isRecipe?"recipe":"measure",list=j=>at.reduce((v,k)=>v[k],j);
  assert(!list(JSON.parse(after)).some(v=>v.properties[key].const==="chainBarCrosscut"));
  const value=isRecipe?{type:"string",minLength:1}:{type:"number",exclusiveMinimum:0};
  const triple={type:"array",items:value,minItems:3,maxItems:3};
  const properties={[key]:{const:"chainBarCrosscut"},family:{enum:["timber","diamondConcrete"]},...Object.fromEntries(fields.map(k=>[k,value])),housing:triple,handle:triple,...(isRecipe?{}:{station:{type:"number"},feed:{type:"array",items:{type:"number"},minItems:2,maxItems:2}})};
  after=applyEdits(after,modify(after,[...at,-1],{type:"object",properties,required:Object.keys(properties),additionalProperties:false},{isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
  const decoded=JSON.parse(after),accepts=new Ajv({strict:false,strictNumbers:true}).compile({oneOf:list(decoded),$defs:decoded.$defs});
  assert(accepts(isRecipe?recipe:measure),JSON.stringify(accepts.errors));
  assert(!accepts({...isRecipe?recipe:measure,family:"concrete"}));
  if(!isRecipe) for(const bad of [{...measure,kerf:0},{...measure,housing:[1,2]},{...measure,station:NaN},{...measure,feed:[0,Infinity]},{...measure,pose:{}}])assert(!accepts(bad));
 }
 edits.push([path,before,after]);
}
for(const parent of ["","📸️snapshot/"]){
 const gp=root+parent+"🔗️.graphql",pp=root+parent+"🛰️.proto",graph=await readFile(gp,"utf8"),proto=await readFile(pp,"utf8");
 let ga=graph+"\nenum Process3dChainBarFamily { TIMBER DIAMOND_CONCRETE }\n";
 let pa=proto+"\nenum Process3dChainBarFamily { CHAIN_BAR_FAMILY_UNSPECIFIED = 0; CHAIN_BAR_FAMILY_TIMBER = 1; CHAIN_BAR_FAMILY_DIAMOND_CONCRETE = 2; }\n";
 for(const [kind,tag,sample] of [["Measure",23,measure],["MeasureRecipe",26,recipe]]){
  const isRecipe=kind==="MeasureRecipe",union="Process3d"+kind,name=union+"ChainBarCrosscut",key=isRecipe?"recipe":"measure";
  const line=ga.split("\n").find(l=>l.startsWith("union "+union+" = "));ga=once(ga,line,line+" | "+name);
  ga+="\ntype "+name+" { "+key+": String! family: Process3dChainBarFamily! "+fields.map(k=>k+": "+(isRecipe?"String":"Binary64Word")+"!").join(" ")+(isRecipe?" housing: [String!]! handle: [String!]!":" housing: [Binary64Word!]! handle: [Binary64Word!]! station: Binary64Word! feed: [Binary64Word!]!")+" }\n";
  const anchor=pa.split("\n").find(l=>l.includes(union+"HorizontalBandCrosscut horizontal_band_crosscut ="));
  pa=once(pa,anchor,anchor+"\n    "+name+" chain_bar_crosscut = "+tag+";");
  const snake=k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
  pa+="\nmessage "+name+" { Process3dChainBarFamily family = 1; "+fields.map((k,i)=>(isRecipe?"string ":"double ")+snake(k)+" = "+(i+2)+";").join(" ")+(isRecipe?" repeated string housing = 9; repeated string handle = 10;":" repeated double housing = 9; repeated double handle = 10; double station = 11; repeated double feed = 12;")+" }\n";
  assert(parseGraphQL(ga).definitions.some(d=>d.name?.value===name));
  const parsed=protobuf.parse(pa),type=parsed.root.lookupType(parsed.package+"."+union);assert.equal(type.fields.chainBarCrosscut.id,tag);
  const payload={chainBarCrosscut:{family:1,...Object.fromEntries([...fields,"housing","handle",...(isRecipe?[]:["station","feed"])].map(k=>[k,sample[k]]))}};
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
 }
 edits.push([gp,graph,ga],[pp,proto,pa]);
}
const tp=root+"📸️snapshot/🟦️.ts",ts=await readFile(tp,"utf8");let ta=ts+'\nexport type Process3dChainBarFamily="timber"|"diamondConcrete";\n';
for(const [name,isRecipe] of [["Process3dMeasure",false],["Process3dMeasureRecipe",true]]){
 const key=isRecipe?"recipe":"measure",discriminant=key+':"chainBarCrosscut"',line=ta.split("\n").find(l=>l.startsWith("export type "+name+"="));
 const kind=isRecipe?"string":"Binary64",triple="["+[kind,kind,kind].join(",")+"]";
 ta=once(ta,line,line.slice(0,-1)+"|{"+discriminant+";family:Process3dChainBarFamily;"+fields.map(k=>k+":"+kind).join(";")+";housing:"+triple+";handle:"+triple+(isRecipe?"":";station:Binary64;feed:[Binary64,Binary64]")+"};");
 const family='oneOf<Process3dChainBarFamily>(r.family,["timber","diamondConcrete"],"chain family")';
 if(isRecipe){
  const a='default:throw Error("Process3d unknown recipe")',args=fields.map(k=>k+":processText(r."+k+")").join(",");
  const branch='case"chainBarCrosscut":{const h=processArray(r.housing),g=processArray(r.handle);if(h.length!==3||g.length!==3)throw Error("Invalid chain body bindings");return{'+discriminant+',family:'+family+','+args+',housing:[processText(h[0]),processText(h[1]),processText(h[2])],handle:[processText(g[0]),processText(g[1]),processText(g[2])]};}';
  ta=once(ta,a,branch+a);
 }else{
  const a='const pose=parseProcess3dPose(r.pose);switch(r.measure)',dims=fields.map(k=>k+":parseBinary64(r."+k+")").join(",");
  const branch='if(r.measure==="chainBarCrosscut"){const d={'+dims+'},housing=triple(r.housing),handle=triple(r.handle),station=parseBinary64(r.station),raw=processArray(r.feed);if(raw.length!==2)throw Error("Invalid chain feed");const feed:[Binary64,Binary64]=[parseBinary64(raw[0]),parseBinary64(raw[1])];if(Object.hasOwn(r,"pose")||![...Object.values(d),...housing,...handle].map(binary64Value).every(v=>Number.isFinite(v)&&v>0)||![station,...feed].map(binary64Value).every(Number.isFinite)||binary64Value(feed[1])<=binary64Value(feed[0]))throw Error("Invalid chain cut");return{measure:"chainBarCrosscut",family:'+family+',...d,housing,handle,station,feed};}';
  ta=once(ta,a,branch+a);
 }
}
edits.push([tp,ts,ta]);
const scalar=import.meta.resolve("@semio-tech/framework/value/ieee754"),source=new Bun.Transpiler({loader:"ts"}).transformSync(ta.replaceAll("@semio-tech/framework/value/ieee754",scalar));
const projected=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const native={measure:"chainBarCrosscut",family:"timber",...Object.fromEntries(fields.map(k=>[k,binary64(measure[k])])),housing:measure.housing.map(binary64),handle:measure.handle.map(binary64),station:binary64(measure.station),feed:measure.feed.map(binary64)};
assert.deepEqual(projected.parseProcess3dMeasure(native),native);assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe),recipe);
assert.throws(()=>projected.parseProcess3dMeasure({...native,feed:[binary64(1),binary64(-1)]}));assert.throws(()=>projected.parseProcess3dMeasure({...native,kerf:binary64(0)}));assert.throws(()=>projected.parseProcess3dMeasure({...native,pose:{}}));assert.throws(()=>projected.parseProcess3dMeasure({...native,family:"concrete"}));
assert(!Bun.argv.includes("--apply"),"Dry-run only");
export const plannedEdits=edits;
console.log("Chain bar wire staged and verified in "+edits.length+" projections; no production writes.");
