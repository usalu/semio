const {Database}=require("bun:sqlite");
const {readFileSync}=require("node:fs");
const fixture=JSON.parse(readFileSync(import.meta.dir+"/ac1018-block-header-dispatch-contract.json","utf8"));
const db=new Database(":memory:");
const query=db.query("select case when json_type(?1, '$.flags') = 'object' and json_type(?1, '$.preview') = 'array' and json_array_length(?1, '$.preview') = 0 and not exists (select 1 from json_each(?1, '$.reactors') where value = 0) then 'encode' else 'reject' end as result");
for(const row of fixture.cases){const actual=query.get(JSON.stringify(row)).result;if(actual!==row.expected)throw Error(row.id+": "+actual+" != "+row.expected);}
console.log("verified "+fixture.cases.length+" contract cases");
