import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {shouldBirthRustPartitionV1} from "../🟦️.ts";
import rows from "./rust-birth.json" with {type:"json"};

test("only the original Darwin setup-all or exact Rust selection requests Rust birth",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){const args=row.args[0]==="repo"?row.args.slice(1):row.args,selection=args.join(" "),allowed=selection==="tools setup all"||selection==="tools setup toolchains rust",oracle=db.query("select ?='darwin' and ?='build-orchestration' and ? and ? as birth").get(row.platform,row.role,allowed?1:0,row.dedicated?1:0) as {birth:number};expect(shouldBirthRustPartitionV1(row.platform,row.role,row.args,row.dedicated)).toBe(row.birth);expect(Boolean(oracle.birth)).toBe(row.birth);}}finally{db.close();}
});
