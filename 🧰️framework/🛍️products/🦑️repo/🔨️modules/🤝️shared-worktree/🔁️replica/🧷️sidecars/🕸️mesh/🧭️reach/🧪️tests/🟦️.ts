import {afterEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {verify,createPublicKey} from "node:crypto";
import {meshAddressUnionV1,meshBannerOkV1,meshClosureMissingPathsV1,meshConnectTimeoutV1,meshEnrolPlanV1,meshEntryAdmittedV1,meshEntryBodyV1,meshEntrySignV1,meshEntryVerifyV1,meshProbeNextV1,meshReachCauseV1,meshReachMatrixV1,meshSelfCheckStepV1,meshServicePriorityV1} from "../🟨️.mjs";
import {meshAuthorizedKeysV1,meshClosureHealV1,meshLaunchScriptsV1,meshPolicyV1,meshServiceDefinitionV1,meshSchemaV1} from "../../🟨️.mjs";

const fixture=JSON.parse(readFileSync(join(import.meta.dir,"..","..","🧪️tests","🧫️fixtures","🧭️reach.json"),"utf8"));
const roots:string[]=[];
afterEach(()=>{for(const path of roots.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-reach-"));roots.push(path);return path;};

test("every cause case gets its verdict and the matrix names the ordered fix",()=>{
 for(const row of fixture.cause)expect(meshReachCauseV1(row.row,fixture.nowMs,fixture.policy),row.name).toBe(row.expected);
 const rows=meshReachMatrixV1({self:"g1-server",origins:["g1-server","g1-m02","g1-m09"],roster:[],parked:["g1-m02"],attestAgeMs:{"g1-m02":10},probes:{},nowMs:fixture.nowMs,policy:fixture.policy});
 expect(rows).toEqual([{originId:"g1-m02",cause:"parked",fix:"none"},{originId:"g1-m09",cause:"never-enrolled",fix:"operator"}]);
});

test("a live sidecar refreshes its entry well inside the stale limit, so lag never makes a live peer stale",()=>{
 expect(meshPolicyV1.reach.entryRefreshMilliseconds*3).toBeLessThanOrEqual(meshPolicyV1.reach.entryStaleMilliseconds);
 expect(meshPolicyV1.reach).toMatchObject({entryRefreshMilliseconds:fixture.policy.reach.entryRefreshMilliseconds,entryStaleMilliseconds:fixture.policy.reach.entryStaleMilliseconds});
});

test("the address union puts the last good address first, a newer store row before the entry and respects the limit",()=>{
 for(const row of fixture.union)expect(meshAddressUnionV1(row.entry,row.store,fixture.policy,row.lastOk),row.name).toEqual(row.expected);
});

test("a failed probe backs off by doubling, a changed address is probed at once and the timeout doubles per attempt",()=>{
 for(const row of fixture.next)expect(meshProbeNextV1({...row,policy:fixture.policy})).toBe(row.expected);
 for(const row of fixture.timeout)expect(meshConnectTimeoutV1(row.attempt,fixture.policy)).toBe(row.expected);
 expect(meshPolicyV1.reach.connectTimeoutMaxSeconds).toBe(fixture.policy.reach.connectTimeoutMaxSeconds);
});

test("the enrol plan lists only the steps whose result does not hold yet",()=>{
 for(const row of fixture.enrol)expect(meshEnrolPlanV1(row.facts),row.name).toEqual(row.expected);
});

test("the loopback banner check and the self-check escalation decide as the fixture says",()=>{
 for(const row of fixture.banner)expect(meshBannerOkV1(row.received)).toBe(row.expected);
 for(const row of fixture.selfCheck)expect(meshSelfCheckStepV1(row.state,row.ok,row.nowMs,fixture.policy),row.name).toEqual(row.expected);
});

test("the service is never a background job: macOS is interactive, Linux gets the weights, the policy of the schema is the fixture's",()=>{
 for(const row of fixture.priority)expect(meshServicePriorityV1(row.platform,fixture.policy)).toBe(row.expected);
 expect(meshPolicyV1.priority).toEqual(fixture.policy.priority);
 const macos=meshServiceDefinitionV1("/m","macos","/h").text;
 expect(macos).toContain("<key>ProcessType</key><string>Interactive</string>");
 expect(macos).not.toContain("Background");
 expect(meshServiceDefinitionV1("/m","linux","/h").text).toContain("CPUWeight=1000\nIOWeight=1000");
});

test("a roster entry signature verifies with the origin key, a changed body or key does not, and the primitive is the one of RFC 8032",()=>{
 const rfc=fixture.rfc8032;
 expect(verify(null,Buffer.from(rfc.messageHex,"hex"),createPublicKey({key:Buffer.from(rfc.publicKey,"base64url"),format:"der",type:"spki"}),Buffer.from(rfc.signature,"base64url"))).toBe(true);
 const {entry,publicKey,signature}=fixture.signed;
 expect(meshEntrySignV1(entry,rfc.privateKey)).toBe(signature);
 expect(meshEntryVerifyV1({...entry,signature},publicKey)).toBe(true);
 expect(meshEntryVerifyV1({...entry,signature,wallMs:entry.wallMs+1},publicKey)).toBe(true);
 expect(meshEntryVerifyV1({...entry,signature,port:22978},publicKey)).toBe(false);
 expect(meshEntryVerifyV1({...entry,addresses:["192.168.178.1"],signature},publicKey)).toBe(false);
 expect(meshEntryVerifyV1(entry,publicKey)).toBe(false);
 expect(meshEntryVerifyV1({...entry,signature},"AAAA")).toBe(false);
 for(const row of fixture.entryBody)expect(meshEntryBodyV1(row.entry)).toBe(row.expected);
 for(const row of fixture.admit)expect(meshEntryAdmittedV1(row.facts),row.name).toBe(row.expected);
});

test("an entry with a forged signature or no signature gives no authorized key",()=>{
 const key=`ssh-ed25519 ${"A".repeat(68)}`,entry={version:1,originId:"g1-m01",platform:"macos",user:"u",port:22977,addresses:["192.168.178.77"],macs:[],userKeys:[{key,fingerprint:"SHA256:x",createdMs:0,activeFromMs:0,retiresMs:9e15}],hostKeys:[{key,fingerprint:"SHA256:y",createdMs:0,activeFromMs:0,retiresMs:9e15}],sequence:2,wallMs:fixture.signed.entry.wallMs};
 const input={revocations:{entries:[]},nowMs:entry.wallMs+1000,gateCommand:"/bin/sh m gate {peer}",policy:meshPolicyV1};
 expect(meshAuthorizedKeysV1({...input,roster:[entry],originKeys:{}})).toBe("");
 const signed={...entry,signature:meshEntrySignV1(entry,fixture.rfc8032.privateKey)};
 expect(meshAuthorizedKeysV1({...input,roster:[signed],originKeys:{"g1-m01":fixture.rfc8032.publicKey}})).toContain("semio-mesh:g1-m01");
 expect(meshAuthorizedKeysV1({...input,roster:[{...signed,port:1}],originKeys:{"g1-m01":fixture.rfc8032.publicKey}})).toBe("");
});

test("the missing closure paths are those of the installed gate that the directory lacks",()=>{
 for(const row of fixture.closure)expect(meshClosureMissingPathsV1(row.wanted,row.present),row.name).toEqual(row.expected);
});

test("a gate that lacks its detach companion gets it back from the synced tree without an operator, and a complete gate is left alone",()=>{
 const source=temporary(),directory=temporary();
 mkdirSync(join(source,"🛡️detach"),{recursive:true});writeFileSync(join(source,"🛡️detach","🟨️.mjs"),"export const detach=1;\n");
 writeFileSync(join(directory,"mesh.mjs"),'import {detach} from "./🛡️detach/🟨️.mjs";\nexport const x=detach;\n');
 const first=meshClosureHealV1({directory,source});
 expect(first.action).toBe("healed");expect(first.installed).toEqual(["🛡️detach/🟨️.mjs"]);
 expect(readFileSync(join(directory,"🛡️detach","🟨️.mjs"),"utf8")).toBe("export const detach=1;\n");
 expect(meshClosureHealV1({directory,source})).toEqual({action:"current",installed:[]});
 rmSync(join(source,"🛡️detach"),{recursive:true});rmSync(join(directory,"🛡️detach"),{recursive:true});
 expect(meshClosureHealV1({directory,source}).action).toBe("source-incomplete");
 expect(existsSync(join(directory,"🛡️detach"))).toBe(false);
});

test("the launch script heals the closure from the synced tree before the service starts and the origin record names that tree",()=>{
 const script=meshLaunchScriptsV1()["mesh.sh"];
 expect(script).toContain("gate-closure");
 expect(script.indexOf("heal")).toBeLessThan(script.indexOf('exec "$recorded"'));
 expect(JSON.stringify(meshSchemaV1.definitions.Messages.const["mesh.closure-healed"])).toContain("de");
});
