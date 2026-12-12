const Ajv2020=require("ajv/dist/2020"),fs=require("node:fs"),path=require("node:path"),dir=import.meta.dir;
const read=name=>JSON.parse(fs.readFileSync(path.join(dir,name),"utf8"));
const schema=read("ifc-bcf-pair-dialect.schema.json"),fixture=read("ifc-bcf-pair-dialect.json"),validate=new Ajv2020({strict:true}).compile(schema),reader=fs.readFileSync(path.join(dir,"ifc-bcf-paired-reader.rs"),"utf8");
if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
for(const key of ["artifactKind","standard","subset"]){const altered={...fixture,[key]:"wrong"};if(validate(altered))throw Error(`accepted invalid ${key}`);}
if(!reader.includes(`artifact_kind: "${fixture.artifactKind}"`)||!reader.includes(`StandardId("${fixture.standard}")`)||!reader.includes("SubsetId::ANY"))throw Error("reader dialect differs from neutral contract");
for(const name of fixture.members)if(!reader.includes(`"${name}"`))throw Error(`reader lacks ${name}`);
console.log("Ajv dialect contract, mutations and staged Rust declaration agree");
