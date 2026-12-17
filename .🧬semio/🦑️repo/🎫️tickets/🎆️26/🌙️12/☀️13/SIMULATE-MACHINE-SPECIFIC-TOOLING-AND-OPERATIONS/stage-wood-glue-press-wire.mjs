import assert from "node:assert/strict";
import {readFile as readDisk} from "node:fs/promises";
import {resolve} from "node:path";
import Ajv from "ajv";
import {parse as parseGraphQL} from "graphql";
import {applyEdits,modify} from "jsonc-parser";
import protobuf from "protobufjs";
import {binary64} from "@semio-tech/framework/value/ieee754";
import {measure,recipe,tool,arrays,fields,signed,booleans,texts,snake} from "./wood-glue-press-lamination-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const prefix=globalThis.gluePressPrefix;
const variant="gluePressLamination",typeSuffix="GluePressLamination";
const readFile=path=>prefix?.get(path)??readDisk(path,"utf8");
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert(anchor);
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
function get(value,path){return path.reduce((v,k)=>v[k],value);}
function scalar(k,isRecipe){
    if(isRecipe) return {type:"string",minLength:1,pattern:"\\S"};
    if(booleans.has(k)) return {type:"boolean"};
    if(texts.has(k)) return {type:"string",minLength:1,pattern:"\\S"};
    
    return signed.has(k)?{type:"number"}:{type:"number",exclusiveMinimum:0};
}
const jsonFiles=[
    ["🔣️.json",[["$defs","Process3dMeasure","oneOf"],["$defs","Process3dMeasureRecipe","oneOf"]]],
    ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",[["properties","step","properties","measure","oneOf"]]],
    ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",[["properties","newMeasure","oneOf"]]],
];
for(const [file,projections] of jsonFiles){
    const path=root+file,before=await readFile(path);
    let after=before;
    for(const at of projections){
        const isRecipe=at.includes("Process3dMeasureRecipe"),key=isRecipe?"recipe":"measure",chosen=isRecipe?tool:fields;
        assert(!get(JSON.parse(after),at).some(x=>x.properties[key].const===variant));
        const props={[key]:{const:variant},...Object.fromEntries(chosen.map(k=>[k,arrays[k]?
            {type:"array",items:scalar(k,isRecipe),minItems:arrays[k],maxItems:arrays[k]}:scalar(k,isRecipe)]))};
        after=applyEdits(after,modify(after,[...at,-1],{type:"object",properties:props,required:Object.keys(props),additionalProperties:false},
            {isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
        const doc=JSON.parse(after),accepts=new Ajv({strict:false,strictNumbers:true}).compile({oneOf:get(doc,at),$defs:doc.$defs});
        assert(accepts(isRecipe?recipe:measure),JSON.stringify(accepts.errors));
        const invalid=isRecipe?[{...recipe,glueWidth:""}]:[{...measure,lowerInput:""},{...measure,lowerInput:"   "},{...measure,lowerPlatenMin:[0,1]},{...measure,spreadConfirmed:1},{...measure,pose:{}}];
        for(const candidate of invalid) assert(!accepts(candidate));
    }
    plannedEdits.push([path,before,after]);
}
for(const parent of ["","📸️snapshot/"]){
    const gp=root+parent+"🔗️.graphql",pp=root+parent+"🛰️.proto",graph=await readFile(gp),proto=await readFile(pp);
    let ga=graph,pa=proto;
    for(const [kind,tag,sample] of [["Measure",58,measure],["MeasureRecipe",61,recipe]]){
        const isRecipe=kind==="MeasureRecipe",union="Process3d"+kind,name=union+typeSuffix,key=isRecipe?"recipe":"measure";
        const chosen=isRecipe?tool:fields,line=ga.split("\n").find(x=>x.startsWith("union "+union+" = "));
        const gql=k=>isRecipe||texts.has(k)?"String":booleans.has(k)?"Boolean":"Binary64Word";
        const pb=k=>isRecipe||texts.has(k)?"string":booleans.has(k)?"bool":"double";
        ga=once(ga,line,line+" | "+name)+"\ntype "+name+" { "+key+": String! "+
            chosen.map(k=>k+": "+(arrays[k]?"["+gql(k)+"!]!":gql(k)+"!")).join(" ")+" }\n";
        const old=protobuf.parse(pa),ut=old.root.lookupType(old.package+"."+union);
        assert(!ut.fieldsArray.some(x=>x.id===tag),union+" tag already used");
        const last=ut.fieldsArray.reduce((a,b)=>a.id>b.id?a:b);
        const anchor=pa.split("\n").find(x=>x.includes(" "+snake(last.name)+" = "+last.id+";"));
        pa=once(pa,anchor,anchor+"\n    "+name+" "+snake(variant)+" = "+tag+";")+"\nmessage "+name+" { "+
            chosen.map((k,i)=>(arrays[k]?"repeated ":"")+pb(k)+" "+snake(k)+" = "+(i+1)+";").join(" ")+" }\n";
        assert(parseGraphQL(ga).definitions.some(x=>x.name?.value===name));
        const parsed=protobuf.parse(pa),type=parsed.root.lookupType(parsed.package+"."+union);
        const payload={[variant]:Object.fromEntries(chosen.map(k=>[k,sample[k]]))};
        assert.equal(type.fields[variant].id,tag);
        for(const field of ut.fieldsArray) assert.equal(type.fields[field.name].id,field.id,field.name);
        assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
    }
    plannedEdits.push([gp,graph,ga],[pp,proto,pa]);
}
const path=root+"📸️snapshot/🟦️.ts",before=await readFile(path);
let s=once(before,"function triple(v:unknown)",`function gluePressText(v:unknown):string{const text=processText(v);if(!text.trim())throw Error("Glue Press lamination parameter identifier required");return text}
function gluePressPairText(v:unknown):[string,string]{const a=processArray(v);if(a.length!==2)throw Error("Glue Press lamination rated interval requires two bindings");return [gluePressText(a[0]),gluePressText(a[1])]}
function gluePressTripleText(v:unknown):[string,string,string]{const a=processArray(v);if(a.length!==3)throw Error("Glue Press lamination machine vector requires three bindings");return [gluePressText(a[0]),gluePressText(a[1]),gluePressText(a[2])]}
function gluePressPair(v:unknown):[Binary64,Binary64]{const a=processArray(v);if(a.length!==2)throw Error("Glue Press lamination rated interval requires two values");return [parseBinary64(a[0]),parseBinary64(a[1])]}
function triple(v:unknown)`);
for(const [name,isRecipe] of [["Process3dMeasure",false],["Process3dMeasureRecipe",true]]){
    const key=isRecipe?"recipe":"measure",disc=key+':"'+variant+'"',chosen=isRecipe?tool:fields;
    const ty=k=>isRecipe||texts.has(k)?"string":booleans.has(k)?"boolean":"Binary64";
    const tuple=k=>"["+Array(arrays[k]).fill(ty(k)).join(",")+"]";
    const line=s.split("\n").find(x=>x.startsWith("export type "+name+"="));
    s=once(s,line,line.slice(0,-1)+"|{"+disc+";"+chosen.map(k=>k+":"+(arrays[k]?tuple(k):ty(k))).join(";")+"};");
    if(isRecipe){
        const anchor='default:throw Error("Process3d unknown recipe")';
        const bindings=tool.map(k=>k+":"+(arrays[k]===2?"gluePressPairText":arrays[k]===3?"gluePressTripleText":"gluePressText")+"(r."+k+")").join(",");
        s=once(s,anchor,'case"'+variant+'":return{'+disc+','+bindings+'};'+anchor);
    }else{
        const anchor='const pose=parseProcess3dPose(r.pose);switch(r.measure)';
        const bindings=fields.map(k=>k+":"+(booleans.has(k)?"boolean":texts.has(k)?"gluePressText":arrays[k]===2?"gluePressPair":arrays[k]===3?"triple":"parseBinary64")+"(r."+k+")").join(",");
        const grammar=JSON.stringify([...signed,...booleans]);
        const branch='if(r.measure==="'+variant+'"){const d={'+bindings+'};if(Object.hasOwn(r,"pose")||!Object.entries(d).every(([k,v])=>typeof v==="boolean"||typeof v==="string"|| (Array.isArray(v)?v:[v]).map(binary64Value).every(n=>Number.isFinite(n)&&('+grammar+'.includes(k)||n>0))))throw Error("Invalid Glue Press lamination measure");return{'+disc+',...d};}';
        s=once(s,anchor,branch+anchor);
    }
}
const scalarPath=import.meta.resolve("@semio-tech/framework/value/ieee754");
const code=new Bun.Transpiler({loader:"ts"}).transformSync(s.replaceAll("@semio-tech/framework/value/ieee754",scalarPath));
const projection=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"));
const native={measure:variant,...Object.fromEntries(fields.map(k=>[k,booleans.has(k)||texts.has(k)?measure[k]:arrays[k]?measure[k].map(binary64):binary64(measure[k])]))};
assert.deepEqual(projection.parseProcess3dMeasure(native),native);
assert.deepEqual(projection.parseProcess3dMeasureRecipe(recipe),recipe);
for(const invalid of [{...native,lowerInput:""},{...native,lowerInput:"   "},{...native,lowerPlatenMin:[binary64(0)]},{...native,spreadConfirmed:1},{...native,pose:{}}]) assert.throws(()=>projection.parseProcess3dMeasure(invalid));
assert.throws(()=>projection.parseProcess3dMeasureRecipe({...recipe,glueWidth:""}));
plannedEdits.push([path,before,s]);
assert(plannedEdits.every(([path])=>Buffer.byteLength(resolve(path))<=256));
console.log("Glue Press lamination wire verified in eight projections; measure tag 58 and recipe tag 61.");
export {plannedEdits};
