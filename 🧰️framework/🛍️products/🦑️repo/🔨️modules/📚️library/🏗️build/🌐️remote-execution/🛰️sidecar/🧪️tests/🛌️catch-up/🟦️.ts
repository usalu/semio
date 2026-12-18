/** 🛌️ Contract: a sidecar launcher whose child ended on a torn checkout while the replica still applies its backlog waits and publishes a typed `replica-catching-up` record instead of climbing the crash ladder; every other end keeps the ladder. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {SIDECAR_CATCH_UP_POLICY_V1,clearSidecarCatchUpV1,publishSidecarCatchUpV1,readSidecarAttestationV1,sidecarCatchUpV1,sidecarReplicaBacklogV1,sidecarTornRefusalV1} from "../../🛌️catch-up/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const directory of scratch)rmSync(directory,{recursive:true,force:true});});
const now=1_800_000_000_000,attest=(incoming:number,age=1000,sync=false):string=>JSON.stringify({wallMs:now-age,sync,queue:{incoming:incoming+7,checkout:incoming}});

test("a torn checkout is told from a bug by the message of the child",()=>{
 for(const text of ["Cannot find module './🫧️hysteresis/🟦️.ts' from '/x/🟦️.ts'","SyntaxError: Export named 'nativeImageBackingPhysicalBytesV1' not found in module '/x.ts'","","  "])expect(sidecarTornRefusalV1(text)).toBe(true);
 for(const text of ["EADDRINUSE: address already in use :::8080","Error: no credential yet"])expect(sidecarTornRefusalV1(text)).toBe(false);
});

test("only a fresh attestation with a queue is a backlog, whatever its sync flag says",()=>{
 expect(sidecarReplicaBacklogV1(attest(11741),now)).toBe(11741);
 expect(sidecarReplicaBacklogV1(attest(11741,1000,true),now)).toBe(11741);
 expect(sidecarReplicaBacklogV1(attest(0),now)).toBeNull();
 expect(sidecarReplicaBacklogV1(attest(5,SIDECAR_CATCH_UP_POLICY_V1.freshMilliseconds+1),now)).toBeNull();
 expect(sidecarReplicaBacklogV1("{",now)).toBeNull();
 expect(sidecarReplicaBacklogV1(undefined,now)).toBeNull();
});

test("a backlog of git objects alone never holds a launcher: only the events that change the checkout count",()=>{
 const gitOnly=JSON.stringify({wallMs:now-1000,sync:true,queue:{incoming:97000,checkout:0}});
 expect(sidecarReplicaBacklogV1(gitOnly,now)).toBeNull();
 expect(sidecarCatchUpV1("Cannot find module 'x'",gitOnly,now)).toBeNull();
 expect(sidecarReplicaBacklogV1(JSON.stringify({wallMs:now-1000,queue:{incoming:97000,checkout:12}}),now)).toBe(12);
});

test("the launcher waits for the replica on a torn checkout with a backlog and keeps the ladder otherwise",()=>{
 expect(sidecarCatchUpV1("Cannot find module 'x'",attest(105104),now)).toEqual({code:"replica-catching-up",events:105104,waitMilliseconds:SIDECAR_CATCH_UP_POLICY_V1.pollMilliseconds});
 expect(sidecarCatchUpV1("Cannot find module 'x'",attest(0),now)).toBeNull();
 expect(sidecarCatchUpV1("EADDRINUSE",attest(105104),now)).toBeNull();
 expect(sidecarCatchUpV1("Cannot find module 'x'",undefined,now)).toBeNull();
});

test("the record of a waiting role is typed, bilingual, written next to the attestation and removed when the role serves",()=>{
 const root=mkdtempSync(join(tmpdir(),"sidecar-catch-up-"));scratch.push(root);
 const store=join(root,"store"),origin=join(store,"v1","origins","g1-m99");
 mkdirSync(origin,{recursive:true});mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"g1-m99",storeRoot:store}));
 writeFileSync(join(origin,"attest.json"),attest(7));
 expect(readSidecarAttestationV1(root)).toBe(attest(7));
 publishSidecarCatchUpV1(root,"agent",7,now-5000,now);
 const record=JSON.parse(readFileSync(join(origin,`${SIDECAR_CATCH_UP_POLICY_V1.file}-agent.json`),"utf8"));
 expect(record).toMatchObject({version:1,atMs:now,roles:[{role:"agent",code:"replica-catching-up",events:7,sinceMs:now-5000}]});
 expect(record.roles[0].en).toContain("7 fleet events");expect(record.roles[0].de).toContain("7 Flottenereignisse");
 clearSidecarCatchUpV1(root,"agent");
 expect(existsSync(join(origin,`${SIDECAR_CATCH_UP_POLICY_V1.file}-agent.json`))).toBe(false);
 expect(readSidecarAttestationV1(join(root,"nowhere"))).toBeUndefined();
});
