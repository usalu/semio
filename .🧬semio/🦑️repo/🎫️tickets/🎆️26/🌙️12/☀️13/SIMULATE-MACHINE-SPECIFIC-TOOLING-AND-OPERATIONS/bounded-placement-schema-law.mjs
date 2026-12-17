import assert from "node:assert/strict";
const Ajv2020=(await import(Bun.resolveSync("ajv/dist/2020",process.cwd()))).default;
const draft7=await Bun.file(Bun.resolveSync("ajv/dist/refs/json-schema-draft-07.json",process.cwd())).json();
const [rootPath,measurePath]=process.argv.slice(2);
const schema=await Bun.file(rootPath).json();
const measures=await Bun.file(measurePath).json();
const ajv=new Ajv2020({strict:false,validateFormats:false});
ajv.addMetaSchema(draft7);
ajv.addSchema(measures);
const verify=ajv.compile(schema);
const variants=Object.fromEntries(measures.properties.newMeasure.oneOf.map(row=>[row.properties.measure.const,row]));
function from(schema){
    if(Object.hasOwn(schema,"const"))return schema.const;
    if(schema.enum)return schema.enum[0];
    if(schema.oneOf)return from(schema.oneOf[0]);
    if(schema.anyOf)return from(schema.anyOf.find(option=>option.type!=="null"));
    if(schema.type==="object")return Object.fromEntries((schema.required??[]).map(name=>[name,from(schema.properties[name])]));
    if(schema.type==="array")return Array.from({length:schema.minItems??1},()=>from(schema.items));
    if(schema.type==="string")return "chosen";
    if(schema.type==="boolean")return true;
    if(schema.type==="null")return null;
    return schema.minimum??1;
}
const expected=[
    ["empty",{},true],
    ["inline positional state",{utility:"workpiece",anchor:[0,0,0],curvePoint:[1,2,-3],position:[-1,0,1],fixtures:null},true],
    ["valid mortiser", {fixtures:{mortiserFixture:[[[1,2,3],[2,3,4]],[[6,7,8],[9,10,11]],[[12,13,14],[15,16,17]]]}},true],
    ["malformed support", {fixtures:{floorSawSupports:[[[1,2,3],[2,3,4]],[[6,7,8],[9,10,11]]]}},false],
    ["unpaired armed capability", {machineId:"cncRouter",fixtures:null},false],
    ["fixture at root", {nailFixture:null},false],
    ["unknown grouped fixture", {fixtures:{unregistered:true}},false],
    ["bad point shape", {position:[1,2]},false],
];
for(const [field,kind] of [["cncFixture","cncRouterSlotRoute"],["wallSawFixture","wallSawPanel"],["palletizerMeasure","palletizeLayer"]]){
    const value=from(variants[kind]);
    expected.push([field,{fixtures:{[field]:value}},true]);
    expected.push([field+" rejects another machine's data",{fixtures:{[field]:{...value,measure:"forstnerBore"}}},false]);
}
for(const [caseId,value,accepted] of expected){
    assert.equal(verify(value),accepted,caseId+": "+JSON.stringify(verify.errors));
}
console.log("Independent Ajv placement law passed "+expected.length+" cases.");
