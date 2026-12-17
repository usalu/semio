import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshDiagnosisV1,meshIdentityKeyV1,meshIdentityPathV1,meshIdentityPathsV1,meshPolicyV1,meshProvisionV1,meshReadStoreV1,meshReasonSummaryV1,meshRosterVerdictsV1,meshSchemaV1,meshUsableRosterV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
setDefaultTimeout(120_000);

const here=import.meta.dir,identity=JSON.parse(readFileSync(join(here,"🧫️fixtures","🪪️identity.json"),"utf8")),rfc=JSON.parse(readFileSync(join(here,"🧫️fixtures","🧭️reach.json"),"utf8")).rfc8032,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-identity-"));scratch.push(path);return path;};
const validate=Object.assign((definition:string,value:unknown)=>{const errors=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value);validate.lastError=errors.length===0?undefined:JSON.stringify(errors[0]);return errors.length===0;},{lastError:undefined as string|undefined});
const schemaOk=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value).length===0;
const identityAt=(state:string)=>{mkdirSync(join(state,"f","identity"),{recursive:true});writeFileSync(join(state,"f","identity","origin.key"),`${rfc.privateKey}\n`);};
const register=(store:string,origin:string,key:string)=>{const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"fleet-auth.json"),JSON.stringify({origin:key}));};
const provision=(store:string,worktree:string,environment:Record<string,string>)=>meshProvisionV1({storeRoot:store,originId:"g1-self",worktree,directory:temporary(),service:false,validate,environment});

test("the identity paths and the reason summaries give the cases of the language-agnostic fixture",()=>{
 expect(schemaOk("IdentityFixture",identity)).toBe(true);
 for(const row of identity.identityPaths)expect(meshIdentityPathV1(row.worktree,row.environment),row.name).toBe(row.expected);
 for(const row of identity.reasonSummaries)expect(meshReasonSummaryV1(row.reasons)).toBe(row.expected);
 expect(meshIdentityPathV1("",{})).toBeUndefined();
});

test("a machine whose state is relocated signs its roster entry with the key below the declared directory, and says where it looked when it finds none",()=>{
 const store=temporary(),worktree=temporary(),state=temporary();
 identityAt(state);
 const environment={SEMIO_MACHINE_STATE_DIRECTORY:state};
 expect(meshIdentityKeyV1(worktree,environment)).toBe(rfc.privateKey);
 expect(meshIdentityKeyV1(worktree,{})).toBeUndefined();
 const signed=provision(store,worktree,environment),entry=()=>JSON.parse(readFileSync(join(store,"v1","fleet","mesh","roster","g1-self.json"),"utf8"));
 expect(typeof entry().signature).toBe("string");
 expect(signed.diagnosis.some((row:{key:string})=>row.key==="mesh.entry-unsigned")).toBe(false);
 const lost=temporary(),other=temporary(),unsigned=provision(other,lost,{}),notice=unsigned.diagnosis.find((row:{key:string})=>row.key==="mesh.entry-unsigned");
 expect(notice?.en).toContain(join(lost,".cache","f","identity","origin.key"));
 expect(notice?.de).toContain("Herkunftsschlüssel");
 expect(meshIdentityPathsV1(lost,{SEMIO_MACHINE_STATE_DIRECTORY:state})).toEqual([join(state,"f","identity","origin.key"),join(lost,".cache","f","identity","origin.key")]);
});

test("the checkout's own cache is the fallback and a key that is not the registered origin key is not used",()=>{
 const worktree=temporary(),state=temporary();
 identityAt(join(worktree,".cache"));
 expect(meshIdentityKeyV1(worktree,{SEMIO_MACHINE_STATE_DIRECTORY:state})).toBe(rfc.privateKey);
 expect(meshIdentityKeyV1(worktree,{},rfc.publicKey)).toBe(rfc.privateKey);
 expect(meshIdentityKeyV1(worktree,{},"MCowBQYDK2VwAyEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA")).toBeUndefined();
});

test("a machine that accepts no peer names the verdict of every roster row and the rows the schema refused",()=>{
 const store=temporary(),worktree=temporary();
 const roster=join(store,"v1","fleet","mesh","roster");mkdirSync(roster,{recursive:true});
 const body=(origin:string)=>({version:1,originId:origin,platform:"macos",user:"u",port:22977,addresses:["10.0.0.9"],macs:[],userKeys:[{key:"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMhD7SnHP0xpB0370uUDfSDrnVRoqiDCW35bEwSpHj9f",fingerprint:"SHA256:Y71Zmwl6VKoAGUsx8GNvE6/wudDS0v6SjigMtnsZz70",createdMs:1,activeFromMs:1,retiresMs:null}],hostKeys:[{key:"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIP1XMFIlbnXWWIbQhAO1iPWHm9zWENPY0k3NpF+RKR/A",fingerprint:"SHA256:WyhhgvdTJveUKUoYz7lJjBoPK6K9p/anvX3QF9DQ6fg",createdMs:1,activeFromMs:1,retiresMs:null}],sequence:1,wallMs:Date.now()});
 writeFileSync(join(roster,"g1-a.json"),JSON.stringify({...body("g1-a"),signature:"A".repeat(86)}));
 writeFileSync(join(roster,"g1-b.json"),JSON.stringify(body("g1-b")));
 writeFileSync(join(roster,"g1-c.json"),JSON.stringify({...body("g1-c"),surprise:true}));
 writeFileSync(join(roster,"g1-d.json"),"{");
 register(store,"g1-a",rfc.publicKey);
 const round=provision(store,worktree,{}),keys=round.diagnosis.map((row:{key:string})=>row.key);
 expect(round.accepted).toBe(0);
 expect(keys).toContain("mesh.store-rejected");
 expect(keys).toContain("mesh.roster-unusable");
 const rejected=round.diagnosis.find((row:{key:string})=>row.key==="mesh.store-rejected"),unusable=round.diagnosis.find((row:{key:string})=>row.key==="mesh.roster-unusable");
 expect(rejected.en).toContain("schema 1, unreadable 1");
 expect(rejected.en).toContain("g1-c.json");
 expect(unusable.en).toContain("bad-signature 1");
 expect(unusable.en).toContain("unsigned 2");
 expect(keys).toContain("mesh.entry-unsigned");
 for(const row of round.diagnosis)expect(schemaOk("Notice",row)).toBe(true);
 const state2={version:1,originId:"g1-self",wallMs:1,service:"running",accepted:0,known:0,sshd:{pid:null,ageMs:null,logTail:"",serviceTail:""},peers:{},probes:{},unmeshed:[],notice:null,diagnosis:round.diagnosis};
 expect(schemaOk("MeshState",state2)).toBe(true);
});

test("the verdicts name why a row is not used and agree with the usable roster",()=>{
 const now=1_000_000_000_000,entry=(origin:string,extra:Record<string,unknown>={})=>({version:1,originId:origin,platform:"linux",user:"u",port:22977,addresses:[],macs:[],userKeys:[],hostKeys:[],sequence:1,wallMs:now,...extra});
 const roster=[entry("g1-stale",{wallMs:now-100*86_400_000,signature:"x"}),entry("g1-revoked",{signature:"x"}),entry("g1-unsigned"),entry("g1-nokey",{signature:"x"}),entry("g1-bad",{signature:"x"})];
 const revocations={version:1,entries:[{kind:"origin",value:"g1-revoked",atMs:1,reason:"test"}]},keys={"g1-bad":rfc.publicKey};
 const verdicts=meshRosterVerdictsV1(roster,revocations,now,meshPolicyV1,keys);
 expect(Object.fromEntries(verdicts.map(row=>[row.originId,row.verdict]))).toEqual({"g1-bad":"bad-signature","g1-nokey":"no-origin-key","g1-revoked":"revoked","g1-stale":"stale","g1-unsigned":"unsigned"});
 expect(meshUsableRosterV1(roster,revocations,now,meshPolicyV1,keys)).toEqual([]);
 const store=temporary();expect(meshReadStoreV1(store).refused).toEqual([]);
 expect(meshDiagnosisV1({originId:"g1-x",identityKey:"k",identityPaths:[],store:{roster:[],revocations:{version:1,entries:[]},originKeys:{},refused:[]},nowMs:now,policy:meshPolicyV1,accepted:0})).toEqual([]);
});
