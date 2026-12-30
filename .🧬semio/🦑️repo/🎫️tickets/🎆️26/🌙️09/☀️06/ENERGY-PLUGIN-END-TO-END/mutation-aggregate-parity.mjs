import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {strict as assert} from "node:assert";
import {parse as parseGraphql} from "graphql";
import protobuf from "protobufjs";
import Ajv from "ajv";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/";
const fixture=JSON.parse(readFileSync(new URL("./mutation-aggregate-parity.json",import.meta.url),"utf8"));
assert(new Ajv().validate({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:3,items:{type:"object",required:["name","field","tag","slug","owner"],properties:{name:{type:"string"},field:{type:"string"},tag:{type:"integer"},slug:{type:"string"},owner:{type:"string"}}}}}},fixture));
const proto=protobuf.parse(readFileSync(root+"🛰️.proto","utf8"),{keepCase:true}).root;
const message=proto.lookupType("EnergyModelMutation"), graphql=parseGraphql(readFileSync(root+"🔗️.graphql","utf8"));
const union=graphql.definitions.find(x=>x.kind==="UnionTypeDefinition"&&x.name.value==="EnergyModelMutation");assert(union);
const aggregate=JSON.parse(readFileSync(root+"🔣️.json","utf8"));
function leaves(folder){return readdirSync(folder,{withFileTypes:true}).flatMap(entry=>{const path=join(folder,entry.name);return entry.isDirectory()?leaves(path):entry.name==="🔣️.json"&&folder.endsWith("🧬️schema")?[JSON.parse(readFileSync(path,"utf8"))]:[]})}
const schemas=leaves(root);
for(const c of fixture.cases){const field=message.fields[c.field];assert(field,c.field);assert.equal(field.id,c.tag);assert.equal(field.type,c.name);assert(proto.lookupType(c.name));assert(union.types.some(x=>x.name.value===c.name));assert(graphql.definitions.some(x=>x.kind==="ObjectTypeDefinition"&&x.name.value===c.name));const matches=schemas.filter(x=>x.title===c.name&&x.$id?.endsWith("/mutation/"+c.slug+"/schema.json"));assert.equal(matches.length,1);const leaf=matches[0];assert.equal(leaf.title,c.name);assert.equal(aggregate.oneOf.filter(x=>x.$ref===leaf.$id).length,1)}
assert.deepEqual(Object.fromEntries(["change_site_latitude","change_site_longitude","change_site_elevation","change_site_time_zone","change_site_north_axis","change_ground_building","change_ground_shallow","change_ground_deep","change_run_start_month","change_run_start_day","change_run_end_month","change_run_end_day","change_run_year"].map((n,i)=>{assert.equal(message.fields[n].id,16+i);return [n,message.fields[n].id]})),Object.fromEntries(Array.from({length:13},(_,i)=>[["change_site_latitude","change_site_longitude","change_site_elevation","change_site_time_zone","change_site_north_axis","change_ground_building","change_ground_shallow","change_ground_deep","change_run_start_month","change_run_start_day","change_run_end_month","change_run_end_day","change_run_year"][i],16+i])));
console.log("Ajv, GraphQL and protobufjs checked three aggregate identities and 13 distinct root tags");
