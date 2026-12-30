import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
const read=(name:string)=>JSON.parse(readFileSync(`${import.meta.dir}/${name}`,"utf8"));
const rows=read("planar-custody.fixture.json"),valid=new Ajv2020().compile(read("planar-custody.fixture.schema.json"));if(!valid(rows))throw Error(JSON.stringify(valid.errors));
const sql=new Database(":memory:").query(`select json_extract(?1,'$.revision')=json_extract(?2,'$.revision') and json_extract(?1,'$.surfaceId')=json_extract(?2,'$.surfaceId') and json_extract(?1,'$.index')=json_extract(?2,'$.index') and json_array_length(?1,'$.vertices')=json_array_length(?2,'$.vertices') as metadata, json_extract(?1,'$.vertices')=json_extract(?2,'$.vertices') as geometry`);
for(const row of rows.cases){const got=sql.get(JSON.stringify(row.before),JSON.stringify(row.after)) as {metadata:number;geometry:number};if(Boolean(got.metadata)!==row.sameMetadata||Boolean(got.geometry)!==row.sameGeometry)throw Error(row.id);console.log(`${row.id} PASS`)}
