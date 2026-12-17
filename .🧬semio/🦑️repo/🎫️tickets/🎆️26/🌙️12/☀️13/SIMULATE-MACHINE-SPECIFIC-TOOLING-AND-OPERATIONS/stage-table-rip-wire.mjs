import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture=JSON.parse(await readFile(import.meta.dir+"/table-rip-cut.json","utf8")).cases[0];
const fields=Object.keys(fixture.tool);
const bindings={radius:"bladeRadius",kerf:"kerf",exposure:"exposure",maximumCutHeight:"maxCutDepth",fenceCapacity:"fenceWidth",maxTravel:"maxTravel",minimumStrip:"minimumStrip",knifeThickness:"knifeThickness",knifeGap:"knifeGap",knifeLength:"knifeLength",knifeHeight:"knifeHeight",guardClearance:"guardClearance",guardThickness:"guardThickness",fenceThickness:"fenceThickness",slotLength:"slotLength",slotWidth:"slotWidth",slotClearance:"slotClearance",tableLength:"tableLength",tableWidth:"tableWidth"};
assert.deepEqual(new Set(fields),new Set(Object.keys(bindings)));
const measure={measure:"tableRip",...fixture.tool,station:fixture.station,fence:fixture.fence,feed:fixture.feed};
const recipe={recipe:"tableRip",...bindings};
const edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
for(const [file,projections] of [["🔣️.json",[["$defs","Process3dMeasure","oneOf"],["$defs","Process3dMeasureRecipe","oneOf"]]],["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",[["properties","step","properties","measure","oneOf"]]],["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",[["properties","newMeasure","oneOf"]]]]){
 const path=root+file,before=await readFile(path,"utf8");let after=before;
 for(const at of projections){
  const isRecipe=at.includes("Process3dMeasureRecipe"),key=isRecipe?"recipe":"measure",list=j=>at.reduce((v,k)=>v[k],j),value=isRecipe?{type:"string",minLength:1}:{type:"number",exclusiveMinimum:0};
  assert(!list(JSON.parse(after)).some(v=>v.properties[key].const==="tableRip"));
  const properties={[key]:{const:"tableRip"},...Object.fromEntries(fields.map(k=>[k,value])),...(isRecipe?{}:{station:{type:"number"},fence:{type:"number"},feed:{type:"array",items:{type:"number"},minItems:2,maxItems:2}})};
  after=applyEdits(after,modify(after,[...at,-1],{type:"object",properties,required:Object.keys(properties),additionalProperties:false},{isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
  const decoded=JSON.parse(after),accepts=new Ajv({strict:false,strictNumbers:true}).compile({oneOf:list(decoded),$defs:decoded.$defs});
  assert(accepts(isRecipe?recipe:measure),JSON.stringify(accepts.errors));
  if(!isRecipe) for(const bad of [{...measure,kerf:0},{...measure,feed:[0]},{...measure,pose:{}},{...measure,station:NaN}])assert(!accepts(bad));
 }
 edits.push([path,before,after]);
}
for(const parent of ["","📸️snapshot/"]){
 const gp=root+parent+"🔗️.graphql",pp=root+parent+"🛰️.proto",graph=await readFile(gp,"utf8"),proto=await readFile(pp,"utf8");let ga=graph,pa=proto;
 for(const [kind,tag,sample] of [["Measure",26,measure],["MeasureRecipe",29,recipe]]){
  const isRecipe=kind==="MeasureRecipe",union="Process3d"+kind,name=union+"TableRip",key=isRecipe?"recipe":"measure",line=ga.split("\n").find(l=>l.startsWith("union "+union+" = "));
  ga=once(ga,line,line+" | "+name);
  ga+="\ntype "+name+" { "+key+": String! "+fields.map(k=>k+": "+(isRecipe?"String":"Binary64Word")+"!").join(" ")+(isRecipe?"":" station: Binary64Word! fence: Binary64Word! feed: [Binary64Word!]!")+" }\n";
  const anchor=pa.split("\n").find(l=>l.includes(union+"ChainBarCrosscut chain_bar_crosscut ="));
  assert(!new RegExp("= "+tag+";").test(pa.slice(pa.indexOf("message "+union+" {"),pa.indexOf("\n}",pa.indexOf("message "+union+" {")))));
  pa=once(pa,anchor,anchor+"\n    "+name+" table_rip = "+tag+";");
  const snake=k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
  pa+="\nmessage "+name+" { "+fields.map((k,i)=>(isRecipe?"string ":"double ")+snake(k)+" = "+(i+1)+";").join(" ")+(isRecipe?"":" double station = 20; double fence = 21; repeated double feed = 22;")+" }\n";
  assert(parseGraphQL(ga).definitions.some(d=>d.name?.value===name));
  const parsed=protobuf.parse(pa),type=parsed.root.lookupType(parsed.package+"."+union);assert.equal(type.fields.tableRip.id,tag);
  const payload={tableRip:Object.fromEntries([...fields,...(isRecipe?[]:["station","fence","feed"])].map(k=>[k,sample[k]]))};
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
 }
 edits.push([gp,graph,ga],[pp,proto,pa]);
}
const tp=root+"📸️snapshot/🟦️.ts",ts=await readFile(tp,"utf8");let ta=ts;
for(const [name,isRecipe] of [["Process3dMeasure",false],["Process3dMeasureRecipe",true]]){
 const key=isRecipe?"recipe":"measure",discriminant=key+':"tableRip"',line=ta.split("\n").find(l=>l.startsWith("export type "+name+"=")),kind=isRecipe?"string":"Binary64";
 ta=once(ta,line,line.slice(0,-1)+"|{"+discriminant+";"+fields.map(k=>k+":"+kind).join(";")+(isRecipe?"":";station:Binary64;fence:Binary64;feed:[Binary64,Binary64]")+"};");
 if(isRecipe){const a='default:throw Error("Process3d unknown recipe")',args=fields.map(k=>k+":processText(r."+k+")").join(",");ta=once(ta,a,'case"tableRip":return{'+discriminant+','+args+'};'+a);}
 else {const a='const pose=parseProcess3dPose(r.pose);switch(r.measure)',dims=fields.map(k=>k+":parseBinary64(r."+k+")").join(",");
 const branch='if(r.measure==="tableRip"){const d={'+dims+'},station=parseBinary64(r.station),fence=parseBinary64(r.fence),raw=processArray(r.feed);if(raw.length!==2)throw Error("Invalid rip feed");const feed:[Binary64,Binary64]=[parseBinary64(raw[0]),parseBinary64(raw[1])];if(Object.hasOwn(r,"pose")||!Object.values(d).map(binary64Value).every(v=>Number.isFinite(v)&&v>0)||![station,fence,...feed].map(binary64Value).every(Number.isFinite)||binary64Value(feed[1])<=binary64Value(feed[0]))throw Error("Invalid table rip");return{measure:"tableRip",...d,station,fence,feed};}';ta=once(ta,a,branch+a);}
}
edits.push([tp,ts,ta]);
const scalar=import.meta.resolve("@semio-tech/framework/value/ieee754"),source=new Bun.Transpiler({loader:"ts"}).transformSync(ta.replaceAll("@semio-tech/framework/value/ieee754",scalar)),projected=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const native={measure:"tableRip",...Object.fromEntries(fields.map(k=>[k,binary64(measure[k])])),station:binary64(measure.station),fence:binary64(measure.fence),feed:measure.feed.map(binary64)};
assert.deepEqual(projected.parseProcess3dMeasure(native),native);assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe),recipe);
assert.throws(()=>projected.parseProcess3dMeasure({...native,kerf:binary64(0)}));assert.throws(()=>projected.parseProcess3dMeasure({...native,pose:{}}));assert.throws(()=>projected.parseProcess3dMeasure({...native,feed:[binary64(1),binary64(-1)]}));
assert(!Bun.argv.includes("--apply"),"Dry-run only");
export const plannedEdits=edits;
console.log("Table rip wire verified in "+edits.length+" projections; no production writes.");
