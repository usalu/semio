import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,appendFileSync,readdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {appendEventsV1} from "../../../📒️journal/🟦️.ts";
import {blindOutcomesV1,contentRunsV1} from "../🟦️.ts";

test("journal decisions retain head, reject an older blind copy, and hold unreadable history",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Ticket scratch required");mkdirSync(base,{recursive:true});const store=mkdtempSync(join(base,"blind-journal-")),path="a.txt",a="a".repeat(64),b="b".repeat(64),origin="g1-test",hlc=(n:number)=>`${1797600000000+n}-000000-${origin}`;
 const event=(n:number,sha256:string)=>({version:1 as const,hlc:hlc(n),operation:"put" as const,path,sha256,bytes:5,executable:false,base:null});
 try{
  const empty=[{path,sha256:a,base:null,executable:false}];
  expect((await blindOutcomesV1(join(store,"missing"),empty)).get(path)?.verdict).toBe("hold");
  expect((await blindOutcomesV1(store,empty)).get(path)?.verdict).toBe("publish");
  await appendEventsV1(store,origin,[event(1,a),event(2,b),event(3,b)]);
  const rows=[{path,sha256:a,base:null,executable:false}];
  expect((await blindOutcomesV1(store,rows)).get(path)).toEqual({verdict:"stale",older:true,head:{hlc:hlc(3),sha256:b,bytes:5,executable:false}});
  expect((await blindOutcomesV1(store,[{...rows[0]!,sha256:b}])).get(path)?.verdict).toBe("adopt");
  expect((await contentRunsV1(store,[{path,sha256:b}])).get(path)).toBe(hlc(2));
  const dir=join(store,"v1","origins",origin,"segments"),segment=join(dir,readdirSync(dir)[0]!);appendFileSync(segment,"not within the published head\n");
  expect((await blindOutcomesV1(store,rows)).get(path)?.verdict).toBe("stale");
  const corrupted=readFileSync(segment);corrupted[0]=33;writeFileSync(segment,corrupted);
  expect((await blindOutcomesV1(store,rows)).get(path)?.verdict).toBe("hold");
  await expect(contentRunsV1(store,[{path,sha256:b}])).rejects.toThrow();
  const controller=new AbortController();controller.abort();await expect(blindOutcomesV1(store,rows,controller.signal)).rejects.toThrow();
 }finally{rmSync(store,{recursive:true,force:true});}
});
