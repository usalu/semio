/** 🏃 Contract: an idle per-checkout service is kept alive only by a live capacity grant of a run of its own checkout (the checkout itself or a folder inside it); a grant of another checkout of the machine, a stale grant, or a grant that names no checkout never keeps it, so idle lane services on a busy fleet worker end after their idle bound. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runInFlightV1} from "../../🏛️service/🌐️host/🟨️.mjs";

const base=mkdtempSync(join(tmpdir(),"run-in-flight-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const lane=join(base,"s","repo-2"),other=join(base,"s","repo-3"),sibling=join(base,"s","repo-20");
const grants=(name:string,rows:Record<string,unknown>[],ageMs=0):string=>{
 const directory=join(base,"grants-"+name);mkdirSync(directory,{recursive:true});
 rows.forEach((row,index)=>{const file=join(directory,`g${index}.json`);writeFileSync(file,JSON.stringify({id:"g"+index,pid:1,...row}));const at=(Date.now()-ageMs)/1000;utimesSync(file,at,at);});
 return directory;
};

test("a live grant of a run of its own checkout or of a folder inside it keeps the service",async()=>{
 expect(await runInFlightV1(lane,{directory:grants("own",[{checkout:lane}])})).toBe(true);
 expect(await runInFlightV1(lane,{directory:grants("inside",[{checkout:join(lane,"🧰️framework")}])})).toBe(true);
});

test("live grants of other checkouts of the machine, a sibling with a common prefix, or with no checkout never keep it",async()=>{
 expect(await runInFlightV1(lane,{directory:grants("foreign",[{checkout:other},{checkout:sibling},{checkout:base},{}])})).toBe(false);
});

test("a grant of its own checkout whose heartbeat is older than two minutes no longer keeps it, and a missing grant directory is no run",async()=>{
 expect(await runInFlightV1(lane,{directory:grants("stale",[{checkout:lane}],180_000)})).toBe(false);
 expect(await runInFlightV1(lane,{directory:join(base,"absent")})).toBe(false);
});

test("the grant of a resident service of its own checkout (operation interactive-service) is no run and never keeps a service alive, so a superseded generation still ends",async()=>{
 expect(await runInFlightV1(lane,{directory:grants("service",[{checkout:lane,operation:"interactive-service"},{checkout:lane,operation:"interactive-service",retainReservation:true}])})).toBe(false);
 expect(await runInFlightV1(lane,{directory:grants("mixed",[{checkout:lane,operation:"interactive-service"},{checkout:lane,operation:"command"}])})).toBe(true);
});
