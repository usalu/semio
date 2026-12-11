import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./cargo-request-vectors.json" with {type:"json"};
import {cargoTestArgumentsV1} from "../🏃️run/🦀️cargo-phases/🟦️.ts";

test("Cargo request vectors match the independent SQLite grammar and phase arguments",()=>{
 const db=new Database(":memory:");
 const sql=`select case when json_extract(?1,'$[0]')='test' and json_extract(?1,'$[1]')='--manifest-path'
  and (json_extract(?1,'$[2]')='Cargo.toml' or json_extract(?1,'$[2]') like '%/Cargo.toml')
  and substr(json_extract(?1,'$[2]'),1,1)<>'/' and instr('/'||json_extract(?1,'$[2]')||'/','/../')=0
  and instr('/'||json_extract(?1,'$[2]')||'/','/./')=0 and instr(json_extract(?1,'$[2]'),'\\')=0
  and instr(json_extract(?1,'$[2]'),':')=0 and instr(json_extract(?1,'$[2]'),'//')=0
  and json_extract(?1,'$[3]')='-p' and json_extract(?1,'$[4]')<>'' and substr(json_extract(?1,'$[4]'),1,1)<>'-'
  and ((json_array_length(?1)=7 and json_extract(?1,'$[5]')='--lib' and json_extract(?1,'$[6]')='--message-format=json-render-diagnostics')
    or (json_array_length(?1)=8 and json_extract(?1,'$[5]')='--test' and json_extract(?1,'$[6]')<>'' and substr(json_extract(?1,'$[6]'),1,1)<>'-' and json_extract(?1,'$[7]')='--message-format=json-render-diagnostics')) then 1 else 0 end as valid`;
 try{for(const row of rows){const result=db.query(sql).get(JSON.stringify(row.selection)) as {valid:number};expect(Boolean(result.valid),row.name).toBe(row.valid);if(row.valid){const prefix=["cargo","--store=shared","--configuration=prototype","--"],selection=row.selection;expect(cargoTestArgumentsV1([...prefix,...selection.slice(0,-1)]),row.name).toEqual([...prefix,...selection]);}}}finally{db.close();}
});
