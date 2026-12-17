import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits,modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/", edits=[];
const fields=["radius","pointAngle","flutedDepth","stroke","boreDepth","remainingWeb","clearance"];
const materials=["mildSteel","timber"];
const fixture=JSON.parse(await readFile(root+"💡️inferences/🧪️tests/🧫️cases/twist-drill.json","utf8"));
const [through,blind]=fixture.tests;
const values={...fixture.tool,boreDepth:blind.stop.boreDepth,remainingWeb:blind.stop.remainingWeb,clearance:through.stop.clearance};
const pose={position:through.entry,axis:[0,0,1],angle:0};
const measure={measure:"twistDrill",...Object.fromEntries(fields.map(key=>[key,values[key]])),through:true,requiredMaterial:"mildSteel",pose};
const recipe={recipe:"twistDrill",...Object.fromEntries(fields.map(key=>[key,key])),through:true,requiredMaterial:"mildSteel"};
const replace=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b);};
for(const [file,projections] of [
  ["🔣️.json",[["$defs","Process3dMeasure","oneOf"],["$defs","Process3dMeasureRecipe","oneOf"]]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",[["properties","step","properties","measure","oneOf"]]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",[["properties","newMeasure","oneOf"]]],
]){
  const path=root+file,before=await readFile(path,"utf8");
  let after=before;
  for(const at of projections){
    const isRecipe=at.includes("Process3dMeasureRecipe"), key=isRecipe?"recipe":"measure";
    const list=json=>at.reduce((value,name)=>value[name],json);
    const variants=list(JSON.parse(after));
    if(!variants.some(row=>row.properties[key].const==="twistDrill")){
      const properties={
        [key]:{const:"twistDrill"},
        ...Object.fromEntries(fields.map(name=>[name,isRecipe?{type:"string",minLength:1}:
          {type:"number",exclusiveMinimum:0,...(name==="pointAngle"?{exclusiveMaximum:Math.PI}:{})}])),
        through:{type:"boolean"},requiredMaterial:{enum:materials},
        ...(isRecipe?{}:{pose:variants.find(row=>row.properties.measure.const==="blindRivet").properties.pose}),
      };
      after=applyEdits(after,modify(after,[...at,-1],{type:"object",properties,additionalProperties:false,required:Object.keys(properties)},
        {isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
    }
    const decoded=JSON.parse(after);
    const accepts=new Ajv({strict:false}).compile({oneOf:list(decoded),$defs:decoded.$defs});
    assert(accepts(isRecipe?recipe:measure),JSON.stringify(accepts.errors));
    assert(!accepts({...isRecipe?recipe:measure,requiredMaterial:"concrete"}));
    if(!isRecipe)assert(!accepts({...measure,pointAngle:Math.PI}));
  }
  edits.push([path,before,after]);
}
const snake=key=>key.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
for(const parent of ["","📸️snapshot/"]){
  const graphPath=root+parent+"🔗️.graphql",protoPath=root+parent+"🛰️.proto";
  const graph=await readFile(graphPath,"utf8"),proto=await readFile(protoPath,"utf8");
  let graphAfter=graph,protoAfter=proto;
  for(const [kind,tag,sample] of [["Measure",18,measure],["MeasureRecipe",22,recipe]]){
    const isRecipe=kind==="MeasureRecipe",union="Process3d"+kind,name=union+"TwistDrill";
    const keys=[...fields,"through","requiredMaterial",...(isRecipe?[]:["pose"])];
    if(!graphAfter.includes("type "+name+" {")){
      const line=graphAfter.split("\n").find(l=>l.startsWith("union "+union+" = "));
      graphAfter=replace(graphAfter,line,line+" | "+name);
      const type=key=>key==="through"?"Boolean":key==="requiredMaterial"?"Process3dStockMaterial":key==="pose"?"Process3dPose":isRecipe?"String":"Binary64Word";
      graphAfter+="\ntype "+name+" { "+(isRecipe?"recipe":"measure")+": String! "+keys.map(key=>key+": "+type(key)+"!").join(" ")+" }\n";
    }
    if(!protoAfter.includes("message "+name+" {")){
      const line=protoAfter.split("\n").find(l=>l.includes(union+"BlindRivet blind_rivet ="));
      protoAfter=replace(protoAfter,line,line+"\n    "+name+" twist_drill = "+tag+";");
      const type=key=>key==="through"?"bool":key==="requiredMaterial"?"Process3dStockMaterial":key==="pose"?"Process3dPose":isRecipe?"string":"double";
      protoAfter+="\nmessage "+name+" { "+keys.map((key,i)=>type(key)+" "+snake(key)+" = "+(i+1)+";").join(" ")+" }\n";
    }
    assert(parseGraphQL(graphAfter).definitions.some(value=>value.name?.value===name));
    const parsed=protobuf.parse(protoAfter);
    const type=parsed.root.lookupType(parsed.package+"."+union);
    const material=parsed.root.lookupEnum(parsed.package+".Process3dStockMaterial");
    const steel=Object.entries(material.values).find(([name])=>name.endsWith("MILD_STEEL"))?.[1];
    assert.equal(type.fields.twistDrill.id,tag);
    const payload={twistDrill:{...Object.fromEntries(keys.map(key=>[key,sample[key]])),requiredMaterial:steel}};
    assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
  }
  edits.push([graphPath,graph,graphAfter],[protoPath,proto,protoAfter]);
}

const tsPath=root+"📸️snapshot/🟦️.ts",ts=await readFile(tsPath,"utf8");
let tsAfter=ts;
for(const [name,isRecipe] of [["Process3dMeasure",false],["Process3dMeasureRecipe",true]]){
  const kind=isRecipe?"recipe":"measure", discriminant=kind+':"twistDrill"';
  if(tsAfter.includes(discriminant))continue;
  const union=tsAfter.split("\n").find(l=>l.startsWith("export type "+name+"="));
  const declarations=fields.map(key=>key+":"+(isRecipe?"string":"Binary64")).join(";");
  const extra=";through:boolean;requiredMaterial:Process3dStockMaterial"+(isRecipe?"":";pose:Process3dPose");
  tsAfter=replace(tsAfter,union,union.slice(0,-1)+"|{"+discriminant+";"+declarations+extra+"};");
  const material='oneOf<Process3dStockMaterial>(r.requiredMaterial,["mildSteel","timber"],"twist drill material")';
  if(isRecipe){
    const a='default:throw Error("Process3d unknown recipe")',args=fields.map(key=>key+":processText(r."+key+")").join(",");
    tsAfter=replace(tsAfter,a,'case"twistDrill":{if(typeof r.through!=="boolean")throw Error("Invalid drill stop");return{'+discriminant+','+args+',through:r.through,requiredMaterial:'+material+'};}'+a);
  } else {
    const a='case"blindRivet":{',args=fields.map(key=>key+":parseBinary64(r."+key+")").join(",");
    tsAfter=replace(tsAfter,a,'case"twistDrill":{\n'+
      '  const dimensions={'+args+'};\n'+
      '  if (typeof r.through!=="boolean" || !Object.values(dimensions).map(binary64Value).every(v=>Number.isFinite(v)&&v>0) ||\n'+
      '    binary64Value(dimensions.pointAngle)>=Math.PI || binary64Value(pose.angle)!==0 || ![...pose.position,...pose.axis].map(binary64Value).every(Number.isFinite)) {\n'+
      '    throw Error("Invalid twist drill");\n  }\n'+
      '  return{measure:"twistDrill",...dimensions,through:r.through,requiredMaterial:'+material+',pose};\n}'+a);
  }
}
edits.push([tsPath,ts,tsAfter]);
const scalar=import.meta.resolve("@semio-tech/framework/value/ieee754");
const source=new Bun.Transpiler({loader:"ts"}).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754",scalar));
const projected=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const native={...measure,...Object.fromEntries(fields.map(key=>[key,binary64(values[key])])),
  pose:{angle:binary64(0),position:pose.position.map(binary64),axis:pose.axis.map(binary64)}};
assert.deepEqual(projected.parseProcess3dMeasure(native),native);
assert.throws(()=>projected.parseProcess3dMeasure({...native,pointAngle:binary64(Math.PI)}));
assert.throws(()=>projected.parseProcess3dMeasure({...native,requiredMaterial:"concrete"}));

const apply=Bun.argv.includes("--apply");
if(apply)for(const [path,before,after] of edits){
  assert.equal(await readFile(path,"utf8"),before,path);
  if(after!==before)await writeFile(path,after);
}
console.log((apply?"Applied":"Verified prospective")+" twist drill schemas in "+edits.length+" projections");
