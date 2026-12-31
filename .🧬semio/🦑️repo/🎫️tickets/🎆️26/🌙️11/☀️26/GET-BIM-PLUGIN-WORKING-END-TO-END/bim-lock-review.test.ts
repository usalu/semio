import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { Database } from "bun:sqlite";
import { assertApprovedBimLockReviewV1, bimLockReportNameV1, describeBimLockReviewV1 } from "./bim-lock-review.ts";
import vectors from "./bim-lock-review.vectors.json";

const identity={planPin:"a".repeat(64),closure:"b".repeat(64),lockStagePins:[{id:"native",sha256:"c".repeat(64)}]};
for(const row of vectors) test("BIM lock review "+row.name,()=>{
  const delta={...identity,extra:row.extra,omitted:row.omitted};
  using db=new Database(":memory:");
  const oracle=db.query(`
    with entries(path, side) as (
      select value, 'extra' from json_each(?1)
      union all select value, 'omitted' from json_each(?2)
    ), invalid as (
      select count(*) as bad from entries where path like '../%'
      or (select count(*) from entries as other where other.path=entries.path)<>1
    )
    select (bad=0 and ?3<>'different' and (?3='exact' or not exists(select 1 from entries))) as accepted
    from invalid
  `).get(JSON.stringify(row.extra),JSON.stringify(row.omitted),row.review) as { accepted:number };
  expect(Boolean(oracle.accepted)).toBe(row.accepted);
  if("invalid" in row&&row.invalid){
    expect(()=>describeBimLockReviewV1(delta,row.review==="different"?"0".repeat(64):undefined)).toThrow();
    return;
  }
  const exact=createHash("sha256").update(db.query("select json_array(1,?1,?2,json(?3),json(?4),json(?5)) as bytes")
    .get(identity.planPin,identity.closure,JSON.stringify(identity.lockStagePins),JSON.stringify([...row.extra].sort()),JSON.stringify([...row.omitted].sort())).bytes).digest("hex");
  const report={...delta,...describeBimLockReviewV1(delta,row.review==="exact"?exact:undefined)};
  expect(report.reviewPin).toBe(exact);
  expect(report.accepted).toBe(row.accepted);
  if(row.accepted) expect(()=>assertApprovedBimLockReviewV1(report,exact)).not.toThrow();
  else expect(()=>assertApprovedBimLockReviewV1(report,exact)).toThrow("approved lock inventory");
});

test("quoting the diagnostic digest cannot replace approval or exact lock slices",()=>{
  const input={...identity,extra:["Cargo.lock"],omitted:[]};
  const unapproved={...input,...describeBimLockReviewV1(input)};
  expect(()=>assertApprovedBimLockReviewV1({...unapproved,accepted:true},unapproved.reviewPin)).toThrow();
  const approved={...input,...describeBimLockReviewV1(input,unapproved.reviewPin)};
  expect(()=>assertApprovedBimLockReviewV1(approved,"d".repeat(64))).toThrow();
  expect(()=>assertApprovedBimLockReviewV1({...approved,extra:[]},approved.reviewPin)).toThrow();
  expect(()=>assertApprovedBimLockReviewV1({...approved,lockStagePins:[{id:"native",sha256:"d".repeat(64)}]},approved.reviewPin)).toThrow();
});

test("BIM lock diagnostics cannot replace an approved or another frozen report",()=>{
  const approved=bimLockReportNameV1("anw","pre-landing",true,true);
  expect(approved).toBe("bim-lock-verification-frozen-anw-pre-landing.json");
  expect(bimLockReportNameV1("anw","pre-landing",true,false)).toBe("bim-lock-verification-frozen-anw-pre-landing.pending.json");
  expect(bimLockReportNameV1("another","pre-landing",true,true)).not.toBe(approved);
  expect(()=>bimLockReportNameV1("../anw","pre-landing",true,true)).toThrow();
});
