import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { promoteReviewedBimPagesV1 } from "./bim-pages-promotion.ts";
import vectors from "./bim-pages-promotion.vectors.json";

const root=join(import.meta.dirname,"🗑️generated"),checkout=join(root,"checkout"),baseline=join(root,"baseline.json");
const encode=(value:unknown)=>Buffer.from(JSON.stringify(value));
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const candidatePin="a".repeat(64),baselinePin="b".repeat(64),sourcePin="e".repeat(64);
const kinds=["browser","visual","speed","upgrade"] as const;

for(const row of vectors)test("BIM Pages promotion "+row.name,async()=>{
  using database=new Database(":memory:");
  const oracle=database.query(`select case when ?1 in ('visual','speed','bundle','native','source','missing') then '[]' when ?1 in ('check','native-stale') or ?2='check' then '[false]' else '[false,true]' end as steps`)
    .get("changed" in row?row.changed:"valid",row.mode) as {steps:string};
  expect(JSON.parse(oracle.steps)).toEqual(row.expected);
  const bytes=new Map<string,Buffer>();
  const proof=(kind:string)=>{
    const path=join(root,"fixtures",kind+".json"),data=encode({kind});
    bytes.set(path,data);
    return {path,pin:sha(data)};
  };
  const changed="changed" in row?row.changed:undefined;
  const buildPath=join(root,"fixtures","build.json"),buildBytes=encode({candidateReceipt:sourcePin});
  const build={path:buildPath,pin:sha(buildBytes)};
  bytes.set(buildPath,buildBytes);
  const mountedDxf=proof("mounted-dxf"),browser=proof("browser"),speed=proof("speed"),upgrade=proof("upgrade"),visual=proof("visual");
  const marker={schema:"semio.bim.pages-pending-review/v1",candidate:join(root,"candidate"),candidatePin,
    build,baseline,baselinePin,checkout,browser,speed,upgrade,sourcePin:changed==="source"?"f".repeat(64):sourcePin,
    mountedDxf:changed==="missing"?undefined:mountedDxf};
  const reviewPath=join(root,"bim-pending-review-test.json"),receipt=encode(marker);
  bytes.set(reviewPath,receipt);
  if(changed==="visual"||changed==="speed")bytes.set(join(root,"fixtures",changed+".json"),encode({kind:"wrong"}));
  const records={browser,visual,speed,upgrade},result:{path:string;sha256:string}={path:join(root,"bundle.json"),sha256:"c".repeat(64)};
  const calls:boolean[]=[];
  const job=promoteReviewedBimPagesV1({root,checkout,baseline,baselinePin,review:{path:reviewPath,pin:sha(receipt)},visual,apply:row.mode==="apply",
    signal:new AbortController().signal},{
      read:async path=>bytes.get(path),
      async verifyMountedDxf(source,pointer){
        expect(source).toBe(sourcePin);
        expect(pointer).toEqual(mountedDxf);
        if(changed==="native")throw Error("mounted DXF test failed");
      },
      async assemble(inputs){expect(inputs).toEqual(records);return result;},
      async verifyBundle(bundle){
        expect(bundle).toEqual(result);
        return Object.fromEntries(kinds.map(kind=>[kind,{path:records[kind].path,sha256:changed==="bundle"?"d".repeat(64):records[kind].pin}]));
      },
      async install(input){
        calls.push(input.apply);
        expect(input.bundle).toEqual(result);
        expect(input.build).toEqual(build);
        if(changed==="native-stale")bytes.delete(mountedDxf.path);
        if(changed==="check")throw Error("checkout changed");
        return {applied:input.apply};
      },
  });
  if("error" in row)await expect(job).rejects.toThrow();
  else expect((await job).report).toEqual({applied:row.mode==="apply"});
  expect(calls).toEqual(row.expected);
});
