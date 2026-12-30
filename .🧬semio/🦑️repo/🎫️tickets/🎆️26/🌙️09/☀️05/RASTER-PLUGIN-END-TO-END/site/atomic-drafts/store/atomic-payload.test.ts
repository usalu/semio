import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./atomic-payload.json";
import schema from "./atomic-payload.schema.json";

test("ordered atomic payload vectors agree with independent SQLite joins",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);using db=new Database(":memory:");
 const sql=`SELECT CASE WHEN json_extract(?1, '$.scope.issuance')<>json_extract(?1, '$.current.issuance') OR json_extract(?1, '$.scope.authority')<>json_extract(?1, '$.current.authority') OR json_extract(?1, '$.scope.revision')<>json_extract(?1, '$.current.revision') THEN 'stale' WHEN json_array_length(?1, '$.original')=0 OR json_array_length(?1, '$.original')<>json_array_length(?1, '$.committed') OR EXISTS(SELECT 1 FROM json_each(?1, '$.original') original LEFT JOIN json_each(?1, '$.committed') committed ON original.key=committed.key WHERE committed.value IS NULL OR json_extract(original.value, '$.id')<>json_extract(committed.value, '$.id') OR json_extract(original.value, '$.payload')<>json_extract(committed.value, '$.payload')) THEN 'different' ELSE 'match' END AS result`;
 const query=db.query(sql);for(const row of fixture.cases)expect((query.get(JSON.stringify(row)) as {result:string}).result,row.id).toBe(row.expected);
});
