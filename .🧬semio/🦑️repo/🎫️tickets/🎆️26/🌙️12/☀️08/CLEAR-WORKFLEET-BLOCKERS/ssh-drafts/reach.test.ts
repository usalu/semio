import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {meshAuthorizedKeysV1,meshPolicyV1,meshSshdConfigV1,meshAddressUnionV1,meshConnectTimeoutV1,meshEnrolPlanV1,meshProbeNextV1,meshReachCauseV1,meshReachMatrixV1} from "../🟨️.mjs";

const meshFixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")),fixtureRoster=()=>meshFixture.roster;
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🧭️reach.json"),"utf8"));

test("every cause case of the reach fixture gets its verdict",()=>{
 for(const row of fixture.cause)expect(meshReachCauseV1(row.row,fixture.nowMs,fixture.policy)).toBe(row.expected);
});

test("the address union puts a newer store row first and ignores an older one",()=>{
 for(const row of fixture.union)expect(meshAddressUnionV1(row.entry,row.store,fixture.policy)).toEqual(row.expected);
});

test("a failed probe is retried with a doubling back-off and a changed address is probed at once",()=>{
 for(const row of fixture.next)expect(meshProbeNextV1({...row,policy:fixture.policy})).toBe(row.expected);
});

test("the connect timeout doubles per attempt up to its maximum",()=>{
 for(const row of fixture.timeout)expect(meshConnectTimeoutV1(row.attempt,fixture.policy)).toBe(row.expected);
});

test("the enrol plan lists only the steps whose result does not hold yet",()=>{
 for(const row of fixture.enrol)expect(meshEnrolPlanV1(row.facts)).toEqual(row.expected);
});

test("the matrix names a cause and the ordered fix for every origin but the own one",()=>{
 const rows=meshReachMatrixV1({self:"g1-server",origins:["g1-server","g1-m02","g1-m09"],roster:[],parked:["g1-m02"],attestAgeMs:{"g1-m02":10},probes:{},nowMs:fixture.nowMs,policy:fixture.policy});
 expect(rows).toEqual([{originId:"g1-m02",cause:"parked",fix:"none"},{originId:"g1-m09",cause:"never-enrolled",fix:"operator"}]);
});

test("trust stays closed: the sshd config is keys only without a tty and every authorized key is restricted and forced to the gate",()=>{
 const config=meshSshdConfigV1({port:22977,hostKey:"/k",pidFile:"/p",authorizedKeys:"/a",user:"u",platform:"macos"});
 for(const line of ["PasswordAuthentication no","PermitTTY no","AllowTcpForwarding no","PubkeyAuthentication yes"])expect(config).toContain(line);
 expect(config).not.toMatch(/StrictHostKeyChecking\s+no/u);
 const text=meshAuthorizedKeysV1({roster:fixtureRoster(),revocations:{origins:[],keys:[]},nowMs:fixture.nowMs,gateCommand:"/bin/sh mesh.sh gate {peer}",policy:meshPolicyV1});
 for(const line of text.trimEnd().split("\n"))expect(line).toMatch(/^restrict,from="[^"]+",command="[^"]+" ssh-ed25519 /u);
});

import {meshBannerOkV1,meshSelfCheckStepV1,meshServicePriorityV1,meshServiceDefinitionV1} from "../🟨️.mjs";

test("a listener that accepts and resets or stays silent fails the banner check, a real sshd passes it",()=>{
 for(const row of fixture.banner)expect(meshBannerOkV1(row.received)).toBe(row.expected);
});

test("two bad handshakes restart the sshd child, three restarts in the window restart the service, old restarts leave the window",()=>{
 for(const row of fixture.selfCheck)expect(meshSelfCheckStepV1(row.state,row.ok,row.nowMs,fixture.policy)).toEqual(row.expected);
});

test("the service priority lines name the scheduling class per platform",()=>{
 for(const row of fixture.priority)expect(meshServicePriorityV1(row.platform,fixture.policy)).toBe(row.expected);
});

test("the macOS mesh service is never a Background job, so builds cannot starve the listener",()=>{
 const definition=meshServiceDefinitionV1("/m","macos","/h");
 expect(definition.text).toContain("<key>ProcessType</key><string>Interactive</string>");
 expect(definition.text).not.toContain("Background");
});
