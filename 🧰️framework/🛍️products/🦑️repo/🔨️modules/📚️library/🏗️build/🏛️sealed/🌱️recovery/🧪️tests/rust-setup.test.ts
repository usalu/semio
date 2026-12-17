import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {isRustSetupRecoveryV1} from "../🟦️.ts";
import rows from "./rust-setup.json" with {type:"json"};

test("only the exact dedicated Darwin Rust setup can use a private candidate",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){const args=row.args[0]==="repo"?row.args.slice(1):row.args,oracle=db.query("select ?='darwin' and ?='tools setup toolchains rust' and ? and ?>0 and not ? as result").get(row.platform,args.join(" "),+row.dedicated,row.kernels,+row.inherited) as {result:number};expect(isRustSetupRecoveryV1(row.platform,row.args,row.dedicated,row.kernels,row.inherited)).toBe(row.recover);expect(Boolean(oracle.result)).toBe(row.recover);}}finally{db.close();}
});
