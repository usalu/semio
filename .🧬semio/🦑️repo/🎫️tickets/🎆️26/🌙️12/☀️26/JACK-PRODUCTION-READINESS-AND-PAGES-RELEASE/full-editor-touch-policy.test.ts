import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./full-editor-touch.json" with {type:"json"};
import {changedSelectionV1} from "./full-editor-touch-policy";

test("the neutral result-to-graph selection cases match the SQLite oracle",()=>{
 const db=new Database(":memory:");try{const oracle=db.query("select json_type(?2,'$.selectedIds')='array' and json_array_length(?2,'$.selectedIds')>0 and json_extract(?1,'$.selectedIds')<>json_extract(?2,'$.selectedIds') as accepted");for(const row of fixture.selectionCases){const result=changedSelectionV1(row.before,row.after),independent=Boolean((oracle.get(JSON.stringify(row.before),JSON.stringify(row.after)) as {accepted:number|null}).accepted);expect(result,row.name).toBe(row.accepted);expect(independent,row.name).toBe(result)}}finally{db.close()}
});
