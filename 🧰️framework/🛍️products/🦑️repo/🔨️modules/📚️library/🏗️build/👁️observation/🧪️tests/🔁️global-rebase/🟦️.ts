import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {rebaseGlobalRowsV1,registerGlobalFactV1,observationRowsHoldV1} from "../../🟨️.mjs";

const old="/Users/x/.lv/o/s/repo-6",now="/Users/x/.lv/o/s/repo-7";
const rows=[
  {kind:"global",path:JSON.stringify(["owner-registry",old,["row","a"]]),fact:JSON.stringify({root:old+"/a",n:1})},
  {kind:"global",path:JSON.stringify(["closure-graph",old,{roots:["{workspaceRoot}/x.ts"]}]),fact:JSON.stringify({answer:"ok"})},
  {kind:"global",path:JSON.stringify(["owner-registry",now,["row","b"]]),fact:"1"},
  {kind:"file",path:old+"/f.ts",fact:"d"},
];

test("a global row is named for the running root in its root, question and answer; other rows and rows under that root stay",()=>{
  const out=rebaseGlobalRowsV1(rows,now) as typeof rows,db=new Database(":memory:");
  try{
    for(const at of [0,1]){
      const [name,,segments]=JSON.parse(rows[at]!.path);
      const one=(sql:string,...args:string[])=>Object.values(db.query(sql).get(...args) as Record<string,string>)[0];
      expect(out[at]!.path).toBe(one("select '[' || json_quote(?1) || ',' || json_quote(?2) || ',' || replace(?3,?4,?2) || ']'",name!,now,JSON.stringify(segments),old));
      expect(out[at]!.fact).toBe(one("select replace(?1,?2,?3)",rows[at]!.fact,old,now));
    }
  }finally{db.close();}
  expect(out[2]).toBe(rows[2]);expect(out[3]).toBe(rows[3]);expect(out.length).toBe(4);
});

test("nothing to rename answers the same array, and an unreadable row stays",()=>{
  expect(rebaseGlobalRowsV1([rows[2]!,rows[3]!],now)).toEqual([rows[2]!,rows[3]!]);
  const same=[rows[2]!];expect(rebaseGlobalRowsV1(same,now)).toBe(same);
  const broken=[{kind:"global",path:"not json",fact:"1"}];expect(rebaseGlobalRowsV1(broken,now)).toBe(broken);
  expect(rebaseGlobalRowsV1(rows,"")).toBe(rows);
});

test("a rebased row holds when the answer under the running root is the stored one, and not otherwise",()=>{
  registerGlobalFactV1("rebase-probe",(root:string,segments:string[],fact:unknown)=>root===now&&(fact as {where:string}).where===root+"/"+segments[0]);
  const stored=[{kind:"global",path:JSON.stringify(["rebase-probe",old,["q"]]),fact:JSON.stringify({where:old+"/q"})}];
  expect(observationRowsHoldV1(stored as never)).toBe(false);
  expect(observationRowsHoldV1(rebaseGlobalRowsV1(stored,now) as never)).toBe(true);
  const changed=[{kind:"global",path:JSON.stringify(["rebase-probe",old,["q"]]),fact:JSON.stringify({where:"elsewhere"})}];
  expect(observationRowsHoldV1(rebaseGlobalRowsV1(changed,now) as never)).toBe(false);
});
