const fs=require("fs"),path=require("path"),Ajv=require("ajv/dist/2020");
const read=name=>JSON.parse(fs.readFileSync(path.join(__dirname,name)));
const ajv=new Ajv({allErrors:true,allowUnionTypes:true}), valid=ajv.compile(read("guest-admission.schema.json")), fixture=read("guest-admission-cases.json");
if(!valid(fixture))throw Error(JSON.stringify(valid.errors));
for(const row of fixture.cases){const x=row.expect;if(["guest-a-source-boundary","guest-b-source-boundary","cancel"].includes(row.refusal)&&(x.emitterStarted||x.guestCompilerStarted))throw Error(row.id+": work escaped source refusal");if(x.guestCompilerStarted&&!x.ordinaryRecheck)throw Error(row.id+": missing compile recheck");}
const bad=structuredClone(fixture);bad.cases[0].expect.releasedBeforeEmitter=false;if(valid(bad))throw Error("missing cleanup guarantee accepted");
console.log(`${fixture.cases.length} proposed guest admission cases validate`);
