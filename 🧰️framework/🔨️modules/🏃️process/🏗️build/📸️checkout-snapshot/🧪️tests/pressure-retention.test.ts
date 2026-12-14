import {afterAll,beforeAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./pressure-retention.json" with {type:"json"};
import {checkoutHolderSameProcessV1,checkoutSnapshotBaseV1,pruneCheckoutSnapshotsV1} from "../🟦️.ts";

let sandbox="";const environment:Record<string,string>={SEMIO_LANGUAGE:"en"};
beforeAll(()=>{sandbox=realpathSync(mkdtempSync(join(tmpdir(),"cs-pressure-")));environment.SEMIO_LAND_CACHE=join(sandbox,"base");});
afterAll(()=>{rmSync(sandbox,{recursive:true,force:true});});

test("beyond the newest snapshots, quiet and without a holder that is still its recorder, a checkout snapshot goes; independent oracle",async()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nv=json.load(sys.stdin)\nrows=sorted(v["rows"],key=lambda r:r["hours"])\nout=[]\nfor i,r in enumerate(rows):\n  held=r["holder"]=="live"\n  quiet=r["hours"]*3600000>=v["quietMs"]\n  if i>=v["retained"] and quiet and not held: out.append(r["id"])\nprint(json.dumps(sorted(out)))`],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as string[];
 expect(expected).toEqual(["a00000000003","a00000000005","a00000000007"]);
 const live=join(sandbox,"live");mkdirSync(live,{recursive:true});writeFileSync(join(live,"package.json"),"{}");
 const base=checkoutSnapshotBaseV1(live,environment),now=Date.now();
 for(const row of vectors.rows){
  const root=join(base,row.id);mkdirSync(root,{recursive:true});writeFileSync(join(root,"file"),"x");
  const receipt=join(root,".snapshot.json");writeFileSync(receipt,JSON.stringify({version:1,bytes:1}));
  const used=new Date(now-row.hours*3600_000);utimesSync(receipt,used,used);
  if(row.holder==="none")continue;
  const holders=join(base,".holders",row.id);mkdirSync(holders,{recursive:true});
  const holder=join(holders,row.holder==="dead"?"2147483646":String(process.pid));writeFileSync(holder,"");
  if(row.holder==="reused"){const early=new Date(now-48*3600_000);utimesSync(holder,early,early);}
 }
 const removed=await pruneCheckoutSnapshotsV1({workspace:live,state:join(sandbox,"state"),environment,retained:vectors.retained,maximumTotalBytes:Number.MAX_SAFE_INTEGER,minimumFreeBytes:0,quietMs:vectors.quietMs});
 expect([...removed].sort()).toEqual(expected);
 for(const row of vectors.rows)expect(existsSync(join(base,row.id)),row.id).toBe(!expected.includes(row.id));
});

test("a holder recorded before its pid's process started is a reused pid",()=>{
 expect(checkoutHolderSameProcessV1(1_000_000,2_000_000)).toBe(true);
 expect(checkoutHolderSameProcessV1(2_000_000,1_000_000)).toBe(false);
 expect(checkoutHolderSameProcessV1(undefined,1_000_000)).toBe(true);
});
