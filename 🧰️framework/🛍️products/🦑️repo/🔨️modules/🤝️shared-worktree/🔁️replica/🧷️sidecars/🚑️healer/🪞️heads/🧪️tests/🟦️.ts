/** 🪞️ Contract: the coordinator repairs a worker that holds an older link of a chain the publisher attested only through the existing authority republish request (never by writing the worker, never beyond the bounds), audits every decision in both languages, leaves everything else to the blocker report and writes nothing in a dry run.
 * @see ../🟨️.mjs @see ../../../../../🎣️tiers/🪞️heads/🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {AUTHORITY_POLICY_V1,takeAuthorityRequestsV1} from "../../../../🏛️authority/🟨️.mjs";
import {HEADS_POLICY_V1,headsSummaryV1,type HeadsRecordV1} from "../../../../../🎣️tiers/🪞️heads/🟨️.mjs";
import {headsAttemptsV1,headsAttestedV1,headsHealRoundV1} from "../🟨️.mjs";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`heads-heal-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const T0=1797564000000,path="🧰️framework/nx@23.2.0.patch",sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const links=[["malformed",`${T0+274839}-000000-g1-m14`],["second",`${T0+280710}-000000-g1-m14`],["third",`${T0+341184}-000000-g1-m14`],["fixed",`${T0+371316}-000000-g1-m14`]] as const;
const common=[{path:"src/a.ts",hlc:`${T0+1000}-000000-g1-m01`}],cut={"g1-m14":{segment:129,bytes:500}};
const record=(originId:string,rows:{path:string;hlc:string}[],wallMs:number):HeadsRecordV1=>({version:1,originId,wallMs,cursors:cut,...headsSummaryV1(rows,64)} as HeadsRecordV1);

function world(label:string){
 const store=temp(`${label}-store`),worktree=temp(`${label}-tree`),directory=join(store,"v1","origins","g1-m14","segments");
 mkdirSync(directory,{recursive:true});
 let base:string|null=null;
 writeFileSync(join(directory,"000000000129.jsonl"),links.map(([text,hlc])=>{const line=JSON.stringify({version:1,hlc,operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base});base=sha(text);return line;}).join("\n")+"\n");
 mkdirSync(join(worktree,"🧰️framework"),{recursive:true});
 writeFileSync(join(worktree,path),"fixed");
 const all=(workerAt:string,wallMs:number,publisher=true)=>{
  const rows=(hlc:string)=>[...common,{path,hlc}];
  return [record("g1-server",rows(links[3][1]),wallMs),record("g1-m03",rows(workerAt),wallMs),record("g1-m02",rows(links[3][1]),wallMs),...publisher?[record("g1-m14",rows(links[3][1]),wallMs)]:[]];
 };
 return {store,worktree,all};
}
const batches=(worktree:string)=>readdirSync(join(worktree,AUTHORITY_POLICY_V1.directory)).filter(name=>name.endsWith(AUTHORITY_POLICY_V1.suffix));
const input=(setup:ReturnType<typeof world>,over:object={})=>({worktree:setup.worktree,storeRoot:setup.store,self:"g1-server",nowMs:T0+400000,records:setup.all(links[0][1],T0+400000),audit:()=>{},...over});

test("a worker on the first link of an attested chain is answered with one authority request on its stale content, audited in both languages",async()=>{
 const setup=world("repair"),audit:Record<string,any>[]=[];
 const result=await headsHealRoundV1(input(setup,{audit:(row:Record<string,any>)=>audit.push(row)}));
 expect(result).toMatchObject({idle:false,compared:4,requested:1,skipped:0});
 expect(batches(setup.worktree)).toHaveLength(1);
 const [request]=takeAuthorityRequestsV1(setup.worktree,T0+400000+AUTHORITY_POLICY_V1.intervalMilliseconds);
 expect(request).toEqual({version:1,path,sha256:sha("fixed"),base:sha("malformed"),hlc:links[3][1],origin:"g1-m03",atMs:T0+400000});
 expect(audit).toHaveLength(1);
 expect(audit[0]).toMatchObject({version:1,healer:"g1-server",peer:"g1-m03",action:"heads-republish",outcome:"requested",detail:{path,from:sha("malformed"),attempt:1}});
 expect(audit[0]!.notice.en).toContain("requested the republish");expect(audit[0]!.notice.de).toContain("angefordert");
});

test("an immediate second round cools down, the next attempts follow the cool-down and the third attempt of the window is the last",async()=>{
 const setup=world("bounds"),audit:Record<string,any>[]=[],cold=HEADS_POLICY_V1.cooldownMilliseconds;
 const at=(ms:number)=>input(setup,{nowMs:T0+ms,records:setup.all(links[0][1],T0+ms),audit:(row:Record<string,any>)=>audit.push(row)});
 expect((await headsHealRoundV1(at(400000))).requested).toBe(1);
 const second=await headsHealRoundV1(at(400000+60000));
 expect(second).toMatchObject({requested:0,skipped:1,reasons:{cooling:1}});
 await headsHealRoundV1(at(400000+120000));
 expect(audit.filter(row=>row.outcome==="skipped")).toHaveLength(1);
 expect((await headsHealRoundV1(at(400000+cold))).requested).toBe(1);
 expect((await headsHealRoundV1(at(400000+2*cold))).requested).toBe(1);
 expect((await headsHealRoundV1(at(400000+3*cold))).reasons).toEqual({exhausted:1});
 expect((await headsHealRoundV1(at(400000+HEADS_POLICY_V1.windowMilliseconds+2*cold+1))).requested).toBe(1);
 expect(batches(setup.worktree).length).toBeGreaterThan(0);
});

test("nothing is requested when the coordinator file moved on, the content is no older link, the publisher does not attest or the cut of the worker is not settled",async()=>{
 const moved=world("moved");writeFileSync(join(moved.worktree,path),"edited since");
 expect(await headsHealRoundV1(input(moved))).toMatchObject({requested:0,reasons:{moved:1}});
 const unattested=world("unattested");
 expect(await headsHealRoundV1(input(unattested,{records:unattested.all(links[0][1],T0+400000,false)}))).toMatchObject({requested:0,reasons:{unattested:1}});
 const noOlder=world("no-older");
 const stranger=`${T0+390000}-000000-g1-m14`;
 writeFileSync(join(noOlder.store,"v1","origins","g1-m14","segments","000000000130.jsonl"),`${JSON.stringify({version:1,hlc:stranger,operation:"put",path,sha256:sha("newer than the fleet head"),bytes:3,executable:false,base:sha("fixed")})}\n`);
 expect(await headsHealRoundV1(input(noOlder,{records:noOlder.all(stranger,T0+400000)}))).toMatchObject({requested:0,reasons:{"not-older":1}});
 const behind=world("behind"),records=behind.all(links[0][1],T0+400000).map(item=>item.originId==="g1-m03"?{...item,cursors:{"g1-m14":{segment:129,bytes:100}}}:item);
 expect(await headsHealRoundV1(input(behind,{records}))).toMatchObject({findings:0,requested:0});
 for(const setup of [moved,noOlder,behind])expect(existsSync(join(setup.worktree,AUTHORITY_POLICY_V1.directory))).toBe(false);
});

test("a dry run requests nothing and writes nothing, a machine that is no coordinator is idle, a settled fleet has no finding",async()=>{
 const setup=world("dry");
 expect(await headsHealRoundV1(input(setup,{dryRun:true}))).toMatchObject({requested:1});
 expect(existsSync(join(setup.worktree,AUTHORITY_POLICY_V1.directory))).toBe(false);
 expect(existsSync(join(setup.worktree,HEADS_POLICY_V1.stateFile))).toBe(false);
 expect(await headsHealRoundV1(input(setup,{self:"g1-m02"}))).toEqual({idle:true});
 const settled=world("settled");
 expect(await headsHealRoundV1(input(settled,{records:settled.all(links[3][1],T0+400000)}))).toMatchObject({findings:0,requested:0});
 expect(JSON.parse(readFileSync(join(settled.worktree,HEADS_POLICY_V1.stateFile),"utf8"))).toMatchObject({version:1,attempts:{}});
});

test("the publisher attestation: the coordinator itself, a record that lists the head or an older one, and a sample that no longer reaches back",()=>{
 const listed={sample:[{path,hlc:links[3][1]}],floor:""},older={sample:[{path,hlc:links[0][1]}],floor:""},full={sample:[{path:"x",hlc:`${T0+999999}-000000-g1-m01`}],floor:`${T0+900000}-000000-g1-m01`};
 expect(headsAttestedV1("g1-server","g1-server",undefined,path,links[3][1])).toBe("ok");
 expect(headsAttestedV1("g1-m14","g1-server",undefined,path,links[3][1])).toBe("missing");
 expect(headsAttestedV1("g1-m14","g1-server",listed,path,links[3][1])).toBe("ok");
 expect(headsAttestedV1("g1-m14","g1-server",older,path,links[3][1])).toBe("missing");
 expect(headsAttestedV1("g1-m14","g1-server",full,path,links[3][1])).toBe("ok");
 expect(headsAttestedV1("g1-m14","g1-server",{sample:[],floor:`${T0}-000000-g1-m01`},path,links[3][1])).toBe("missing");
});

test("the attempts of a path count only inside the window",()=>{
 const state={attempts:{k:[T0,T0+HEADS_POLICY_V1.windowMilliseconds-5,T0+HEADS_POLICY_V1.windowMilliseconds+5,"x"]}};
 expect(headsAttemptsV1(state,"k",T0+HEADS_POLICY_V1.windowMilliseconds+10)).toEqual({attempts:2,lastMs:T0+HEADS_POLICY_V1.windowMilliseconds+5,times:[T0+HEADS_POLICY_V1.windowMilliseconds-5,T0+HEADS_POLICY_V1.windowMilliseconds+5]});
 expect(headsAttemptsV1(undefined,"k",T0)).toEqual({attempts:0,lastMs:null,times:[]});
});
