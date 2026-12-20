/** 📣️ Contract: a divergence of the heads of a worker that lasts the bound becomes one fleet blocker per worker and path through the blockers domain with both hlcs, their digests and a bilingual fix suggestion; the coordinator judges every worker, every other machine only itself; a repeated check reports once per repeat interval, an ended divergence is forgotten, and a failing submission is swallowed and said in both languages.
 * @see ../🟦️.ts @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Blockers} from "../../../../🚧️blockers/🟦️.ts";
import {HEADS_POLICY_V1,headsFileV1,headsSummaryV1,type HeadsRecordV1} from "../../../🎣️tiers/🪞️heads/🟨️.mjs";
import {createDivergenceReporterV1,createRealDivergenceReporterV1,divergenceKeyV1,divergenceRequestV1,readHeadsRecordsV1,type DivergenceReportRequestV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`divergence-report-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const T0=1797564000000,link1=`${T0+274839}-000000-g1-m14`,link4=`${T0+371316}-000000-g1-m14`,path="🧰️framework/nx@23.2.0.patch",cut={"g1-m14":{segment:129,bytes:500}};
const common=[{path:"src/a.ts",hlc:`${T0+1000}-000000-g1-m01`},{path:"src/b.ts",hlc:`${T0+2000}-000000-g1-m02`}];
const record=(originId:string,rows:{path:string;hlc:string}[],wallMs:number):HeadsRecordV1=>({version:1,originId,wallMs,cursors:cut,...headsSummaryV1(rows,64)} as HeadsRecordV1);
const records=(wallMs:number)=>[record("g1-server",[...common,{path,hlc:link4}],wallMs),record("g1-m02",[...common,{path,hlc:link4}],wallMs),record("g1-m03",[...common,{path,hlc:link1}],wallMs)];
const digests=new Map([[`${path}\0${link1}`,{sha256:"c".repeat(64)}],[`${path}\0${link4}`,{sha256:"3".repeat(64)}]]);

test("the request names worker and path, both hlcs with their digests in both languages, and the fix suggestion of the repair mechanism",()=>{
 const [finding]=(()=>{const rows=records(T0);return [{worker:"g1-m03",against:"authority" as const,reference:"g1-server",verdict:"diverged" as const,buckets:[7],paths:[{path,reference:link4,other:link1,bound:null}]}];})();
 const request=divergenceRequestV1(finding!,finding!.paths[0],"equal",digests);
 expect(request.summary).toBe(`Head of ${path} on g1-m03 differs from the fleet`);
 expect(request.agent).toBe("fleet-replica-divergence");
 expect(request.severity).toBe("degrading");
 expect(request.suggestion?.scope).toBe("fleet");
 expect(request.suggestion?.kind).toBe("fix");
 expect(request.suggestion?.summary).toContain("repo replica quarantine --reassert");
 expect(request.suggestion?.summary).toContain("reassert-authority");
 expect(request.suggestion?.summary).toContain(" / ");
 for(const needle of [link1,link4,"cccccccccccc","333333333333","holds","hält","g1-server","g1-m03"])expect(request.detail).toContain(needle);
 expect(request.evidence).toEqual(["v1/origins/g1-m03/heads.json","v1/origins/g1-server/heads.json"]);
 const bucket=divergenceRequestV1({...finding!,paths:[]},undefined,"equal",digests);
 expect(bucket.summary).toBe("Heads on g1-m03 differ from the fleet in buckets 7");
 expect(bucket.detail).toContain("Eimern");
 expect(divergenceKeyV1(finding!,finding!.paths[0])).not.toBe(divergenceKeyV1(finding!,undefined));
});

const reporterOf=(self:string,current:{now:number;records:HeadsRecordV1[]},sent:DivergenceReportRequestV1[],said:string[]=[],fail=false)=>createDivergenceReporterV1({self,now:()=>current.now,read:async()=>current.records,resolve:()=>digests,schedule:run=>run(),submit:request=>{if(fail)throw Error("disk full");sent.push(request);},say:line=>said.push(line)});

test("a divergence is reported only after it lasted the bound, once per repeat interval, and an ended divergence is forgotten",async()=>{
 const current={now:T0,records:records(T0)},sent:DivergenceReportRequestV1[]=[],tick=reporterOf("g1-server",current,sent);
 await tick();expect(sent).toHaveLength(0);
 current.now=T0+HEADS_POLICY_V1.persistMilliseconds-1;current.records=records(current.now);await tick();expect(sent).toHaveLength(0);
 current.now=T0+HEADS_POLICY_V1.persistMilliseconds;current.records=records(current.now);await tick();await tick();
 expect(sent.map(each=>each.summary)).toEqual([`Head of ${path} on g1-m03 differs from the fleet`]);
 current.now+=HEADS_POLICY_V1.repeatMilliseconds-1;current.records=records(current.now);await tick();expect(sent).toHaveLength(1);
 current.now+=1;current.records=records(current.now);await tick();expect(sent).toHaveLength(2);
 current.now+=1000;current.records=[record("g1-server",[...common,{path,hlc:link4}],current.now),record("g1-m03",[...common,{path,hlc:link4}],current.now)];await tick();
 current.now+=1000;current.records=records(current.now);await tick();
 current.now+=HEADS_POLICY_V1.persistMilliseconds;current.records=records(current.now);await tick();
 expect(sent).toHaveLength(3);
});

test("the coordinator judges every worker, any other machine only itself against the authority record",async()=>{
 const current={now:T0,records:[...records(T0),record("g1-m04",[...common,{path,hlc:link1}],T0)]},coordinator:DivergenceReportRequestV1[]=[],worker:DivergenceReportRequestV1[]=[],other:DivergenceReportRequestV1[]=[];
 const ticks=[reporterOf("g1-server",current,coordinator),reporterOf("g1-m03",current,worker),reporterOf("g1-m02",current,other)];
 for(const tick of ticks)await tick();
 current.now=T0+HEADS_POLICY_V1.persistMilliseconds;current.records=[...records(current.now),record("g1-m04",[...common,{path,hlc:link1}],current.now)];
 for(const tick of ticks)await tick();
 expect(coordinator.map(each=>each.summary).sort()).toEqual([`Head of ${path} on g1-m03 differs from the fleet`,`Head of ${path} on g1-m04 differs from the fleet`]);
 expect(worker.map(each=>each.summary)).toEqual([`Head of ${path} on g1-m03 differs from the fleet`]);
 expect(other).toEqual([]);
});

test("a failing submission is swallowed and said in both languages",async()=>{
 const current={now:T0,records:records(T0)},said:string[]=[],tick=reporterOf("g1-server",current,[],said,true);
 await tick();current.now=T0+HEADS_POLICY_V1.persistMilliseconds;current.records=records(current.now);
 await expect(tick()).resolves.toBeUndefined();
 expect(said.some(line=>line.includes("disk full")&&line.includes(" / ")&&line.includes("Kopf-Abweichung"))).toBe(true);
});

test("the real reporter reads the records of the fleet store and files one blocker in the blockers domain; a coordinator reads every origin, a worker only the authority and itself",async()=>{
 const store=temp("store"),root=temp("root"),clock={now:T0};
 const write=(item:HeadsRecordV1)=>{mkdirSync(join(store,"v1","origins",item.originId),{recursive:true});writeFileSync(headsFileV1(store,item.originId),JSON.stringify(item));};
 const publish=()=>{for(const item of records(clock.now))write(item);};
 publish();
 expect((await readHeadsRecordsV1(store,["g1-server","g1-m03"])).map(each=>each.originId)).toEqual(["g1-server","g1-m03"]);
 expect(await readHeadsRecordsV1(store,["g1-m99"])).toEqual([]);
 const tick=createRealDivergenceReporterV1({root,origin:"g1-server",store,say:()=>{},now:()=>clock.now});
 await tick();clock.now+=HEADS_POLICY_V1.persistMilliseconds;publish();await tick();
 await new Promise(done=>setTimeout(done,300));
 const list=new Blockers(root,"g1-server").list({},Date.now()).blockers;
 expect(list.map(each=>each.summary)).toEqual([`Head of ${path} on g1-m03 differs from the fleet`]);
});
