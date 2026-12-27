import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,realpathSync,rmSync,writeFileSync,mkdirSync,unlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "./🔣️cases.json" with {type:"json"};
import roster from "../🔣️roster.json" with {type:"json"};
import {readFundedRetirementIntentV1,publishFundedRetirementIntentV1,markFundedRetirementIntentAbsentV1,finishFundedRetirementIntentV1,type FundedRetirementIntentV1} from "./🟦️.ts";
test("durable intent refuses ambiguous state and advances only exact predecessor",async()=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"fri-"))),directory=join(root,"child"),id="a".repeat(32),request={version:1 as const,allocation:id,parentIdentity:"test",directory,filesystemBytes:4096,maximumPhysicalBytes:2048,policySha256:"b".repeat(64)},allocation={id,owner:"test",kind:"compiler-state" as const,bytes:4096,phase:"committed" as const,child:request};
 const row={version:1,phase:"prepared",request,allocation,receiptSha256:"c".repeat(64),stageSha256:roster.expected.some(({name})=>name==="substrate-birth.json")?"e".repeat(64):null,claim:null,roster:roster.expected.map(({name,kind,device,inode,mode})=>({name,kind,device,inode,mode}))} as FundedRetirementIntentV1,check=()=>{},pending=directory+".funded-retirement.pending";
 const db=new Database(":memory:");db.exec("CREATE TABLE intent (phase TEXT NOT NULL, digest TEXT NOT NULL); INSERT INTO intent VALUES ('prepared','original')");
 try{
  expect(cases.length).toBe(4);writeFileSync(pending,"partial");await expect(readFundedRetirementIntentV1(request,check)).rejects.toThrow();unlinkSync(pending);expect(await readFundedRetirementIntentV1(request,check)).toBeUndefined();
  mkdirSync(directory);expect(await readFundedRetirementIntentV1(request,check)).toBeUndefined();await publishFundedRetirementIntentV1(row,check);expect(await readFundedRetirementIntentV1(request,check)).toEqual(row);await expect(publishFundedRetirementIntentV1(row,check)).rejects.toThrow();
  await expect(markFundedRetirementIntentAbsentV1(row,check)).rejects.toThrow();rmSync(directory,{recursive:true});
  const stale={...row,receiptSha256:"d".repeat(64)};await expect(markFundedRetirementIntentAbsentV1(stale,check)).rejects.toThrow();expect(db.query("UPDATE intent SET phase='absent' WHERE phase='prepared' AND digest='stale'").run().changes).toBe(0);
  const absent=await markFundedRetirementIntentAbsentV1(row,check);expect(absent.phase).toBe("absent");expect(db.query("UPDATE intent SET phase='absent' WHERE phase='prepared' AND digest='original'").run().changes).toBe(1);expect(await readFundedRetirementIntentV1(request,check)).toEqual(absent);await finishFundedRetirementIntentV1(absent,check);expect(await readFundedRetirementIntentV1(request,check)).toBeUndefined();
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
