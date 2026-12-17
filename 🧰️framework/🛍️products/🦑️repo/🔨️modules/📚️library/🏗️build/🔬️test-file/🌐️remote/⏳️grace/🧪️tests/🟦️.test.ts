import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import vectors from "./vectors.json" with {type:"json"};
import {testFileRemoteGraceMsV1,testFileSettleWithinV1} from "../🟦️.ts";

test("remote grace agrees with the independent SQLite oracle",()=>{const db=new Database(":memory:"),sql=db.query("select min(?1,max(?2,?3+coalesce(?4,?5)*?6/10000)) as grace");for(const row of vectors.cases){const p=vectors.policy,oracle=sql.get(p.ceilingMs,p.floorMs,p.baseMs,row.expected,p.unknownExpectedMs,p.factorBasisPoints) as {grace:number};expect(oracle.grace).toBe(row.grace);expect(testFileRemoteGraceMsV1(row.expected??undefined,p)).toBe(oracle.grace);}db.close();});
test("settled remote results and failures retain their outcome",async()=>{expect(await testFileSettleWithinV1(Promise.resolve("remote"),100)).toEqual({pending:false,value:"remote"});await expect(testFileSettleWithinV1(Promise.reject(Error("remote failed")),100)).rejects.toThrow("remote failed");let finish!:(value:string)=>void;const offered=new Promise<string>(resolve=>{finish=resolve});expect(await testFileSettleWithinV1(offered,1)).toEqual({pending:true});finish("late");expect(await offered).toBe("late");});
