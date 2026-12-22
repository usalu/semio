import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {sealedExactSourceV1,sealedPolicyV1,sealedReceiptOfV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./exact-source.json" with {type:"json"};

test("exact receipts retain fresh source whatever their capture time and refuse any drift",()=>{
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Receipt"});using db=new Database(":memory:");const policy={...sealedPolicyV1,stampedFiles:[]};
 for(const row of rows){const tree=row.tree==="missing"?null:{files:row.tree==="gone"?[["gone/never-there.ts","0".repeat(64),"0:0"]]:[],directories:[],listings:[],absent:row.tree==="stale"?["Cargo.toml"]:[]};const value={version:2,entry:"entry",digest:"a".repeat(64),loader:"b".repeat(64),createdAtMs:12,...row.captured===null?{}:{capturedAtMs:row.captured},...row.exact?{exactSource:true}:{},changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree};const receipt=sealedReceiptOfV1(value);expect(Boolean(receipt),row.name).toBe(row.valid);expect(Boolean(validate(value)),row.name).toBe(row.valid);const oracle=db.query("select ?1 and ?2 and ?3 and ?4 as accepted").get(Number(row.valid),Number(row.exact),Number(row.tree==="fresh"),Number(row.captured!==null)) as {accepted:number};expect(sealedExactSourceV1(process.cwd(),receipt,policy,{}),row.name).toBe(Boolean(oracle.accepted));expect(Boolean(oracle.accepted),row.name).toBe(row.adopt);}
});
