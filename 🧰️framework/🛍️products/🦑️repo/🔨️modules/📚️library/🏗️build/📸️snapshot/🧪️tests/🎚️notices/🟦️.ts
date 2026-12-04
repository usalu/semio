import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import corpus from "./🔣️.json" with {type:"json"};
import {snapshotDueV1,snapshotNoticesV1,type SnapshotReceiptV1} from "../../🟦️.ts";

test("snapshot progress distinguishes a live digest from a frozen root in both languages",()=>{
 const database=new Database(":memory:");
 try{for(const row of corpus.cases){
  const receipt={version:1,digest:"sha256:0123456789abcdef",files:1,copied:1,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:"/live",snapshotRoot:"/snapshot",mode:row.mode} as SnapshotReceiptV1;
  const [en,de]=snapshotNoticesV1(receipt,["en","de"]);
  const oracle=database.query("select case ?1 when 'root' then ?2 else ?3 end as text");
  expect(en).toContain((oracle.get(row.mode,corpus.cases[0]!.en,corpus.cases[1]!.en) as {text:string}).text);
  expect(de).toContain((oracle.get(row.mode,corpus.cases[0]!.de,corpus.cases[1]!.de) as {text:string}).text);
  expect(en).not.toContain(row.mode==="digest"?corpus.cases[0]!.en:corpus.cases[1]!.en);
  expect(de).not.toContain(row.mode==="digest"?corpus.cases[0]!.de:corpus.cases[1]!.de);
 }}finally{database.close();}
 expect(snapshotDueV1(["run","project:target"],{})).toBe("digest");
});

 test("inconsistent notices describe the bounded list as examples in both languages",()=>{
 const row=corpus.inconsistent,receipt={version:1,digest:"sha256:0123456789abcdef",files:4,copied:4,removed:0,rounds:2,consistent:false,moved:row.moved,seconds:0,liveRoot:"/live",snapshotRoot:"/snapshot",mode:"root"} as SnapshotReceiptV1;
 const [en,de]=snapshotNoticesV1(receipt,["en","de"]);
 expect(en).toContain(row.en);expect(de).toContain(row.de);
 });
