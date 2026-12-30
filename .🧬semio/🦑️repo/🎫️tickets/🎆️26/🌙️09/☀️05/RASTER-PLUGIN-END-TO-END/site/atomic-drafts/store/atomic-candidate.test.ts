import {readFileSync} from "node:fs";
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./atomic-candidate.json";
import schema from "./atomic-candidate.schema.json";

test("ordered atomic identity candidates agree with independent SQLite joins",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 const tsv=readFileSync(new URL("./atomic-candidate.tsv",import.meta.url),"utf8").trimEnd().split("\n");
 expect(tsv).toEqual(fixture.cases.map(v=>[v.id,v.originalEdit,v.committedEdit,v.originalIds.join(","),v.committedIds.map(x=>x??"~").join(","),v.forwards,[v.scope.issuance,v.scope.authority,v.scope.revision].join(","),[v.current.issuance,v.current.authority,v.current.revision].join(","),v.expected].join("\t")));
 using db=new Database(":memory:");
 const sql=`SELECT CASE WHEN json_extract(?1, '$.scope.issuance')<>json_extract(?1, '$.current.issuance') OR json_extract(?1, '$.scope.authority')<>json_extract(?1, '$.current.authority') OR json_extract(?1, '$.scope.revision')<>json_extract(?1, '$.current.revision') THEN 'stale' WHEN json_extract(?1, '$.originalEdit')='' OR length(CAST(json_extract(?1, '$.originalEdit') AS BLOB))>256 OR json_extract(?1, '$.originalEdit')<>json_extract(?1, '$.committedEdit') OR json_array_length(?1, '$.originalIds')=0 OR json_array_length(?1, '$.originalIds')<>json_array_length(?1, '$.committedIds') OR json_array_length(?1, '$.originalIds')<>json_extract(?1, '$.forwards') OR EXISTS(SELECT 1 FROM json_each(?1, '$.originalIds') AS original LEFT JOIN json_each(?1, '$.committedIds') AS committed ON original.key=committed.key WHERE original.value='' OR length(CAST(original.value AS BLOB))>256 OR committed.value IS NULL OR original.value<>committed.value) THEN 'different' ELSE 'match' END AS result`;
 const query=db.query(sql);for(const row of fixture.cases)expect((query.get(JSON.stringify(row)) as {result:string}).result,row.id).toBe(row.expected);
});
