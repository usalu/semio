import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./cad-archive-edit-reload-schema.json";
import {Database} from "bun:sqlite";
import rows from "./cad-archive-edit-reload-cases.json";
import {archiveEditReloadAccepted,archiveVisibleState} from "./cad-archive-edit-reload.ts";
test("archive restore requires an actual edit and ready exact restoration",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 const db=new Database(":memory:");
 for(const row of rows){
  const oracle=db.query("SELECT json_array_length(?1)>0 AND json_array_length(?2)=json_array_length(?1)+1 AND NOT EXISTS (SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2)) AND json(?2)=json(?3) AND ?4=\"ready\" AS ok").get(JSON.stringify(row.before),JSON.stringify(row.edited),JSON.stringify(row.restored),row.state) as {ok:number};
  expect(Boolean(oracle.ok),row.name).toBe(row.accepted);
  expect(archiveEditReloadAccepted(row.before,row.edited,row.restored,row.state),row.name).toBe(row.accepted);
 }
 db.close();
});

test("visible state keeps document identity and transforms but ignores runtime presentation",()=>{
 const base={id:"object-a",position:[0,0,0],rotation:[0,0,0,1],scale:[1,1,1]};
 expect(archiveVisibleState(0,[{...base,meshId:"runtime-one",selected:true}])).toEqual(archiveVisibleState(0,[{...base,meshId:"runtime-two",selected:false}]));
 expect(archiveVisibleState(0,[base])).not.toEqual(archiveVisibleState(0,[{...base,position:[1,0,0]}]));
 expect(()=>archiveVisibleState(0,[base,base])).toThrow();
});
