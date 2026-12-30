import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {enterLaneV1,lanePathsV1} from "../../../🧵️lane/🟦️.ts";
import {tryClaimV1} from "../../../🔒️lock/🟦️.ts";
import {selectedLaneArgumentsV1,selectedLaneV1} from "../🟦️.ts";
import corpus from "./🔣️.json";
const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!);mkdirSync(base,{recursive:true});
const area=mkdtempSync(join(base,"selected-")),root=join(area,"u");
afterAll(()=>rmSync(area,{recursive:true,force:true}));
const ports={busy:{census:()=>({cwd:false,open:false})},compiler:()=>false};
test("exact lane retirement respects independent SQLite verdicts and preserves every other lane",()=>{
 const oracle=new Database(":memory:");
 const query=oracle.query("select case when ?1 or ?2 or ?3 then \"held\" else \"removed\" end as verdict");
 for(const row of corpus.cases){
  const id="q"+row.id,other="o"+row.id,owner=enterLaneV1(root,id),otherOwner=enterLaneV1(root,other);otherOwner.release();
  if(!row.live)owner.release();
  const paths=lanePathsV1(root,id);
  if(row.restart){const record=JSON.parse(readFileSync(paths.metadata,"utf8"));writeFileSync(paths.metadata,JSON.stringify({...record,holdUntilMs:Date.now()+60000}));}
  const guarded={...ports,compiler:()=>row.compiler};
  expect((query.get(Number(row.live),Number(row.restart),Number(row.compiler)) as {verdict:string}).verdict).toBe(row.expected);
  expect(selectedLaneV1(root,id,false,guarded).status).toBe(row.expected==="removed"?"eligible":"held");
  expect(selectedLaneV1(root,id,true,guarded).status).toBe(row.expected);
  expect(existsSync(paths.base)).toBe(row.expected!=="removed");expect(existsSync(lanePathsV1(root,other).base)).toBe(true);
  owner.release();
 }
 oracle.close();
});
test("malformed selected commands cannot fall through to broad cleanup",()=>{
 expect(selectedLaneArgumentsV1(["--root",root,"--lane","qidle"])).toBe("qidle");
 for(const args of [["--root",root,"--lane"],["--root",root,"--lane=qidle"],["--root",root,"--lane","../other"],["--root",root,"--lane","qidle","--capacity","1"]])expect(()=>selectedLaneArgumentsV1(args)).toThrow();
 expect(selectedLaneV1(root,"absent",true,ports).status).toBe("unavailable");
});

test("an independently held exclusive collection claim prevents retirement",()=>{
 const id="qclaimed",owner=enterLaneV1(root,id);owner.release();const claim=tryClaimV1(join(root,"k"),"lane-"+id);expect(claim).toBeDefined();
 try{expect(selectedLaneV1(root,id,true,ports).status).toBe("held");expect(existsSync(lanePathsV1(root,id).base)).toBe(true);}finally{claim?.release();}
});

test("invalid recorded restart custody fails closed",()=>{
 const id="qinvalid",owner=enterLaneV1(root,id);owner.release();const paths=lanePathsV1(root,id),record=JSON.parse(readFileSync(paths.metadata,"utf8"));
 writeFileSync(paths.metadata,JSON.stringify({...record,holdUntilMs:"invalid"}));expect(selectedLaneV1(root,id,true,ports).status).toBe("unavailable");expect(existsSync(paths.base)).toBe(true);
});

test("a compiler that starts before the claim recheck prevents retirement",()=>{
 const id="qrace",owner=enterLaneV1(root,id);owner.release();let checks=0;
 expect(selectedLaneV1(root,id,true,{...ports,compiler:()=>++checks>1}).status).toBe("held");expect(checks).toBe(2);expect(existsSync(lanePathsV1(root,id).base)).toBe(true);
});
test("both owned operator entry points route a selected lane without broad collection",async()=>{
 for(const source of ["../../../📜️core.ts","../../../📜️script.ts"]){
  const {manageV1}=await import(source);expect(await manageV1(["plan","--root",root,"--lane","absent"])).toEqual({lane:"absent",status:"unavailable"});
  await expect(manageV1(["gc","--root",root,"--lane=absent","--capacity","1"])).rejects.toThrow();
 }
});

test("holder evidence is checked without changing the plan",()=>{
 const oracle=new Database(":memory:");
 try{for(const row of corpus.holders){
  const id="h"+row.id,owner=enterLaneV1(root,id);owner.release();const paths=lanePathsV1(root,id),marker=join(paths.live,"holder"),content="raw" in row?row.raw:JSON.stringify(row.marker);
  writeFileSync(marker,content);
  const valid="marker" in row&&Number.isSafeInteger(row.marker.pid)&&row.marker.pid>0&&Number.isSafeInteger(row.marker.startMs)&&row.marker.startMs!>0;
  expect((oracle.query("select case when ?1 then 'eligible' else 'held' end as verdict").get(Number(valid)) as {verdict:string}).verdict).toBe(row.expected);
  expect(selectedLaneV1(root,id,false,ports).status).toBe(row.expected);expect(readFileSync(marker,"utf8")).toBe(content);
  expect(selectedLaneV1(root,id,true,ports).status).toBe(row.expected==="eligible"?"removed":"held");
 }}finally{oracle.close();}
});
