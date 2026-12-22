import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {linkSync,mkdtempSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {readNativeImageCustodyRecordV1,requireNativeImageCustodyRecordUnchangedV1} from "../🟦️.ts";

const protocol=schema.definitions.ImageCustodyRecordProtocol.const,scratch=()=>mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"custody-record-"));

test.each(cases)("image custody record: $name",row=>{
 const root=scratch();
 try{
  if(row.content!==null)writeFileSync(join(root,protocol.filename),row.content);
  using db=new Database(":memory:");
  const oracle=row.content===null?"absent":(db.query("select case when json_valid(?1) and length(cast(?1 as blob))<=?2 and json_type(?1)='object' then (select count(*) from json_each(?1))=2 and json_extract(?1,'$.version')=1 and json_extract(?1,'$.custody')='published' else 0 end ok").get(row.content,protocol.maximumBytes) as {ok:number}).ok?"accepted":"refused";
  expect(oracle).toBe(row.expected);
  if(row.expected==="refused")expect(()=>readNativeImageCustodyRecordV1(root)).toThrow();
  else expect(readNativeImageCustodyRecordV1(root)?.filename).toBe(row.expected==="absent"?undefined:protocol.filename);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("image custody record is the declared file and detects change before cleanup",()=>{
 const root=scratch(),path=join(root,"custody.json");
 try{
  expect(protocol.filename).toBe("custody.json");
  writeFileSync(path,'{"version":1,"custody":"published"}\n');
  const record=readNativeImageCustodyRecordV1(root)!;expect(record.path).toBe(path);requireNativeImageCustodyRecordUnchangedV1(record);
  utimesSync(path,new Date(1e12),new Date(1e12));expect(()=>requireNativeImageCustodyRecordUnchangedV1(record)).toThrow("Original image custody record changed before cleanup");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("image custody record refuses linked lookalikes",()=>{
 const root=scratch(),path=join(root,"custody.json");
 try{
  writeFileSync(join(root,"other"),'{"version":1,"custody":"published"}\n');symlinkSync(join(root,"other"),path);expect(()=>readNativeImageCustodyRecordV1(root)).toThrow();rmSync(path);
  linkSync(join(root,"other"),path);expect(()=>readNativeImageCustodyRecordV1(root)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
