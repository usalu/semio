import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🎯️selector.json" with {type:"json"};
import {isExactAutomaticRustReclaimV1,isRustReclaimOriginalSelectionV1} from "../🎯️selector/🟦️.ts";

test("automatic Rust reclaim requires the exact authored command",()=>{
 const db=new Database(":memory:"),oracle=db.query("SELECT json_array_length(?1)=2 AND json_extract(?1, '$[0]')='run' AND json_extract(?1, '$[1]')='repo-cache-reset:cache-reclaim-rust' AS admitted");
 try{for(const row of cases){const expected=Boolean((oracle.get(JSON.stringify(row.args)) as {admitted:number}).admitted);expect(expected).toBe(row.expected);expect(isExactAutomaticRustReclaimV1(row.args)).toBe(expected);expect(isRustReclaimOriginalSelectionV1(["repo",...row.args])).toBe(expected);}}finally{db.close();}
});
