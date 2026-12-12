import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import Ajv from 'ajv';
const root=process.argv[2];
const load=(path:string)=>JSON.parse(readFileSync(join(root,path),'utf8'));
const artifact=load('🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔣️.json').$defs.ArtifactDialect;
const opening=load('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧬️schema/🔣️.json').$defs.DocumentOpeningRefV1;
const rows=[['ArtifactDialect',artifact,{artifactKind:'s.stdio.ifc',standard:'4x3',subset:'*'}],['PluginDocumentTarget',opening,{documentId:'terrain-1',schema:'gis.terrain',spaceId:'space-1'}]] as const;
const ajv=new Ajv({strict:false});
for(const [name,schema,valid] of rows){const check=ajv.compile(schema);if(!check(valid)||check({...valid,unexpected:true}))throw Error(name+' closed-schema validation failed');console.log(name+' accepts valid fields and rejects extras');}
