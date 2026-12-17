import assert from "node:assert/strict";
const schemaPath=process.argv[2], fixtureSource=process.argv[3], measurePath=process.argv[4];
const before=await Bun.file(schemaPath).text();
const source=await Bun.file(fixtureSource).text();
const measures=await Bun.file(measurePath).json();
const tree=JSON.parse(before);
const ref=name=>({$ref:"#/$defs/"+name});
const anyOf=definition=>({anyOf:[{type:"null"},definition]});
const name={type:["string","null"]};
const point=(items,size)=>({type:"array",minItems:size,maxItems:size,items});
const number={type:"number"};
const measure=(kind)=>{
    assert(measures.properties.newMeasure.oneOf.some(item=>item.properties?.measure?.const===kind),kind);
    return anyOf({allOf:[{$ref:measures.$id+"#/properties/newMeasure"},{properties:{measure:{const:kind}}}]});
};
const defs={
    Point2:point(number,2),
    Point3:point(number,3),
    Span2:point(ref("Point2"),2),
    Span3:point(ref("Point3"),2),
    VacuumHold:{type:"object",additionalProperties:false,required:["centers","cupRadius","pressureDelta","friction","lateralLoad","upwardLoad","safetyFactor"],properties:{
        centers:point(ref("Point2"),2), cupRadius:number, pressureDelta:number, friction:number, lateralLoad:number, upwardLoad:number, safetyFactor:number,
    }},
};
const witness={
    counterboreFixture:anyOf(point(ref("Span3"),2)),
    mortiserFixture:anyOf(point(ref("Span3"),3)),
    nailFixture:anyOf(point(ref("Span3"),2)),
    screwGunFixture:anyOf(point(ref("Span3"),2)),
    diamondPowerFixture:anyOf(point(ref("Span3"),2)),
    floorSawSupports:anyOf(point(ref("Span2"),2)),
    cncFixture:measure("cncRouterSlotRoute"),
    wallSawFixture:measure("wallSawPanel"),
    palletizerMeasure:measure("palletizeLayer"),
    orbitalHold:anyOf(ref("VacuumHold")),
};
const camel=name=>name.replace(/_([a-z])/g,(_match,c)=>c.toUpperCase());
const fields=type=>{
    const body=source.split("struct "+type+" {\n")[1]?.split("\n}")[0];
    assert(body,type);
    return body.split("\n").map(line=>line.trimStart().split(/:\s*/,2));
};
const fixtureProperties=Object.fromEntries(fields("PlacementFixtures").map(([key,type])=>{
    const property=camel(key), definition=type.startsWith("Option<String>")?name:witness[property];
    assert(definition,property);
    return [property,definition];
}));
defs.PlacementFixtures={type:"object",additionalProperties:false,properties:fixtureProperties};
const roots=Object.fromEntries(fields("PlacementHover").map(([key,type])=>{
    const property=camel(key);
    const definition=type.startsWith("Option<String>")?name:property==="fixtures"?anyOf(ref("PlacementFixtures")):anyOf(ref("Point3"));
    return [property,definition];
}));
assert.equal(Object.keys(roots).length,7);
assert.equal(Object.keys(fixtureProperties).length,34);
const after=JSON.stringify({...tree,properties:roots,$defs:defs},null,2)+"\n";
if(process.argv.includes("--mount")) {assert.equal(await Bun.file(schemaPath).text(),before);await Bun.write(schemaPath,after);}
console.log("Placement schema matches all seven bounded root fields and all 34 owned witness fields.");
