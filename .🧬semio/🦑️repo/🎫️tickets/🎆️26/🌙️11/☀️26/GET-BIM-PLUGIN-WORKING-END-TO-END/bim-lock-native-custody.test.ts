import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { assertBimNativeLockCustodyV1, assertRecoveredLockPostimages } from "./bim-lock-native-custody.ts";
import vectors from "./bim-lock-native-custody.vectors.json";

const pin="a".repeat(64), sourceCut="b".repeat(64), anchorPin="c".repeat(64), id="20261230T160755434Z-88724-v4z5k0";
const paths=["/held/anw","/held/anw/parts/1"];
const planned=[["s/Cargo.lock","write"],["retained/Cargo.lock","write"],["retired/Cargo.lock","delete"]];
for(const row of vectors) test("BIM native custody "+row.name,()=>{
  using database=new Database(":memory:");
  const oracle=database.query(`
    with planned(path,op) as (select value->>0,value->>1 from json_each(?1)),
    observed(path,op) as (select value->>0,value->>1 from json_each(?2))
    select (?3='finished' and coalesce(?4,1)=0 and ?5='exact' and ?6<>'different' and
      (select count(*)=count(distinct path) from observed) and
      not exists(select path,op from observed except select path,op from planned)) as valid
  `).get(JSON.stringify(planned),JSON.stringify(row.entries),row.state,row.exitCode,row.result,('record' in row?row.record:null)??'exact') as {valid:number};
  expect(Boolean(oracle.valid)).toBe(row.valid);
  const publication=JSON.stringify({version:1,command:"lock",status:"passed",stage:row.result==="exact"?paths[0]:"/other",stages:paths});
  const record='record' in row?row.record:undefined;
  const run={id,pid:88724,version:1,state:row.state,exitCode:row.exitCode,command:"repo tools exec --light bun -- bim-frozen-lock.ts am anw "+pin.slice(0,12),
    startedAtMs:1000,finishedAtMs:2000,result:[record==="short"?publication.slice(0,60):record==="different"?"different":publication]};
  const plan={schema:"semio.bim.native-lock-plan-readback/v1",resolveId:id,planPin:pin,sourceCut,anchorPin,affected:3,total:4,
    locks:{regenerate:planned.slice(0,2).map(([path])=>path),remove:[planned[2]![0]]}};
  const check=()=>assertBimNativeLockCustodyV1({run,plan,publication,id,planPin:pin,sourceCut,anchorPin,input:"am",output:"anw",paths,
    entries:row.entries.map(([path,op])=>({path,op}))});
  if(row.valid) expect(check()).toEqual({id,pid:88724,affected:3,unchanged:3-row.entries.length});
  else expect(check).toThrow();
});

test("recovered physical bytes must appear in the final stage or match the frozen base", () => {
  const hash = "a".repeat(64), another = "b".repeat(64), path = "bim/Cargo.lock";
  const retained = [{ path, hash }];
  expect(() => assertRecoveredLockPostimages(retained, [{ path, after: hash }], () => another)).not.toThrow();
  expect(() => assertRecoveredLockPostimages(retained, [], () => hash)).not.toThrow();
  expect(() => assertRecoveredLockPostimages(retained, [{ path, after: null }], () => hash)).toThrow();
  expect(() => assertRecoveredLockPostimages(retained, [{ path, after: another }], () => hash)).toThrow();
  expect(() => assertRecoveredLockPostimages(retained, [], () => another)).toThrow();
});
