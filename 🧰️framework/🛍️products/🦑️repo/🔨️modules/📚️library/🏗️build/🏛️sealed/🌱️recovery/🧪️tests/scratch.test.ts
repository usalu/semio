import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {privateRustRecoveryBaseV1} from "../🏃️run/🟦️.ts";
import rows from "./scratch.json" with {type:"json"};

test("private Rust recovery uses only explicitly declared machine scratch",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("select case when substr(?,1,1)='/' then ?||'/f/tmp' else null end as path").get(row.state,row.state) as {path:string|null};expect(privateRustRecoveryBaseV1({SEMIO_MACHINE_STATE_DIRECTORY:row.state})??null).toBe(row.expected);expect(oracle.path).toBe(row.expected);}}finally{db.close();}
});
