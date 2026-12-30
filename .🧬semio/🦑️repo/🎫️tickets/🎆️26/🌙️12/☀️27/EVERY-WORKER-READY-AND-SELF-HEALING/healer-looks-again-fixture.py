"""👁️ Starts healer-looks-again-stage from live (refuses an existing stage) and writes its fixture cases and its test file, no rule yet. Never touches live."""
import hashlib,json,os
S=os.path.expanduser('~/.local/share/semio/healer-looks-again-stage');R='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/'
assert not os.path.exists(S),'stage exists'
bases={}
for n in ['🟨️.mjs','🟨️.d.mts','🧬️schema/🔣️.json','🦀️.rs','🧪️tests/🟦️.ts','🧪️tests/🧫️fixtures/🔣️.json','🧪️tests/🐍️oracle/🐍️.py','🧪️tests/🦀️.rs','🩹️held-release/🧪️tests/↩️restore.ts']:
    b=open(R+n,'rb').read();bases[R+n]=hashlib.sha256(b).hexdigest()
    for d in ('tree/','base/'):
        f=S+'/'+d+R+n;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'wb').write(b)
bases[R+'🧪️tests/👁️look-again.test.ts']=None
json.dump({'version':1,'id':'healer-looks-again-stage','lane':'agent','title':'PREPARED, lands only after the user says yes: the healer looks again right before an order that ends or resets a sync, and gives none while its own records are stale','after':[],'bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
H=S+'/tree/'+R
def edit(p,old,new):
    t=open(H+p,encoding='utf-8').read();assert t.count(old)==1,(p,old[:80],t.count(old));open(H+p,'w',encoding='utf-8').write(t.replace(old,new))
F='🧪️tests/🧫️fixtures/🔣️.json';d=json.load(open(H+F,encoding='utf-8'))
base=next(c for c in d['plan'] if any(s['action']=='restart-replica' for s in c['expected']))
NOW=base['nowMs'];MIN=60000
def target(age):
    t=json.loads(json.dumps(next(t for t in base['targets'] if t['origin']==next(s['peer'] for s in base['expected'] if s['action']=='restart-replica'))))
    t['origin']='g1-m08';t['attest']={'ageMs':age,'digest':base['pinned']};t['activity']=None;return t
def plan(age,history):return {'nowMs':NOW,'pinned':base['pinned'],'hourCount':0,'history':history,'targets':[target(age)]}
good={'attestAgeMs':8000,'writtenAgeMs':0,'readMilliseconds':40}
def case(name,age,history,eyes,expected,action='restart-replica'):return {'name':name,'peer':'g1-m08','action':action,'eyes':eyes,'input':plan(age,history),'expected':expected}
d['look']=[
 case('g1-m01 at the start of its round: m08 attested nothing for 20 minutes, the order stands',20*MIN,{},good,None),
 case('g1-m01 at 10:19:42: m08 attested 2 minutes ago and g1-m22 restarted it 12 minutes ago',123000,{'g1-m08|restart-replica':NOW-715000},good,'changed'),
 case('the restart of another healer alone withdraws the order',20*MIN,{'g1-m08|restart-replica':NOW-715000},good,'changed'),
 case('the fresh attestation alone withdraws the order',123000,{},good,'changed'),
 case('a healer whose own attestation is 1000 s old gives no order',20*MIN,{},{**good,'attestAgeMs':1000000},'own-attest'),
 case('a healer without an attestation of its own gives no order',20*MIN,{},{**good,'attestAgeMs':None},'own-attest'),
 case('a healer at the limit of its own attestation still orders',20*MIN,{},{**good,'attestAgeMs':120000},None),
 case('a healer whose write to the store fails gives no order',20*MIN,{},{**good,'writtenAgeMs':None},'own-write'),
 case('a healer whose last write is older than the limit gives no order',20*MIN,{},{**good,'writtenAgeMs':120001},'own-write'),
 case('a healer whose reading takes over ten seconds gives no order',20*MIN,{},{**good,'readMilliseconds':10001},'slow-read')]
t=open(H+F,encoding='utf-8').read();a=t.index('\n "plan": [')
block=json.dumps(d['look'],ensure_ascii=False,indent=1).replace('\n','\n ')
open(H+F,'w',encoding='utf-8').write(t[:a]+'\n "look": '+block+','+t[a:])
Z='🧬️schema/🔣️.json'
edit(Z,'        "assign": {"type": "array"','''        "look": {"description": "EN: Whether an order that ends or resets a peer's sync still stands at the second look (`healLookV1`): `input` is the plan input read again, `expected` null to act, else why not. DE: Ob ein Befehl, der die Synchronisation eines Peers beendet oder zurücksetzt, beim zweiten Blick noch gilt.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "peer", "action", "eyes", "input", "expected"], "properties": {"name": {"type": "string"}, "peer": {"$ref": "#/definitions/Origin"}, "action": {"$ref": "#/definitions/Action"}, "eyes": {"$ref": "#/definitions/Eyes"}, "input": {"type": "object"}, "expected": {"enum": [null, "changed", "own-attest", "own-write", "slow-read"]}}}},
        "assign": {"type": "array"''')
edit(Z,'    "Lease": {','''    "Eyes": {"description": "EN: What a healer can tell about its own access to the store at a second look: the age of its own newest attestation there, the age of its last successful write there (0 when the write of this look succeeded, null when it failed and none is known) and how long the writing and reading took. DE: Was ein Healer über seinen eigenen Zugriff auf den Speicher weiß: Alter seiner eigenen Attestierung, Alter seines letzten gelungenen Schreibens und Dauer von Schreiben und Lesen.", "type": "object", "additionalProperties": false, "required": ["attestAgeMs", "writtenAgeMs", "readMilliseconds"], "properties": {"attestAgeMs": {"type": ["integer", "null"], "minimum": 0}, "writtenAgeMs": {"type": ["integer", "null"], "minimum": 0}, "readMilliseconds": {"type": "integer", "minimum": 0}}},
    "Lease": {''')
open(H+'🧪️tests/👁️look-again.test.ts','w',encoding='utf-8').write('''import {afterEach,expect,test} from "bun:test";
import {generateKeyPairSync} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import * as heal from "../🟨️.mjs";
import {meshEntrySignV1} from "../../🕸️mesh/🧭️reach/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[],MINUTE=60_000;
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-look-"));scratch.push(path);return path;};
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},heal.healSchemaV1).validate(value).length===0;
const originKeys:Record<string,string>={},identities=new Map<string,string>();
const entry=(originId:string)=>{
 if(!identities.has(originId)){const pair=generateKeyPairSync("ed25519");originKeys[originId]=pair.publicKey.export({format:"der",type:"spki"}).toString("base64url");identities.set(originId,pair.privateKey.export({format:"der",type:"pkcs8"}).toString("base64url"));}
 const body={version:1,originId,platform:"macos",user:"u",port:22977,addresses:["10.0.0.9"],macs:["3c:9c:0f:81:4c:aa"],userKeys:[],hostKeys:[],sequence:1,wallMs:Date.now()};
 return {...body,signature:meshEntrySignV1(body,identities.get(originId)!)};
};
const attest=(store:string,origin:string,ageMs:number)=>{const file=join(store,"v1","origins",origin,"attest.json");mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify({wallMs:Date.now()-ageMs,daemonDigest:""}));};
const answer=(input:{verb:string})=>input.verb==="status"?{status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:Date.now(),uptimeSeconds:1,load:0,diskFreeBytes:null,bootVersion:null,replicaPid:null,stopped:[],zombies:[]}}}:{status:0,answer:{ok:true,result:{}}};
const round=(store:string,self:string,peers:string[],call:(input:any)=>Promise<any>)=>heal.healRoundV1({storeRoot:store,self,directory:temporary(),roster:[entry(self),...peers.map(entry)],revocations:{version:1,entries:[]},originKeys,pinned:null,call,settleMs:1,policy:{...heal.healPolicyV1,assignees:3}} as never);

test("the second look gives the cases of the language-agnostic fixture",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 for(const row of fixture.look){
  expect(validate("Eyes",row.eyes)).toBe(true);
  expect([row.name,(heal as any).healLookV1(row.peer,row.action,row.eyes,heal.healPlanV1(row.input))]).toEqual([row.name,row.expected]);
 }
});

test("today: g1-m01 planned from what it read, another step took long, and it sees that g1-m08 attested again and that g1-m22 restarted it",async()=>{
 const store=temporary(),verbs:string[]=[];
 attest(store,"g1-m01",5_000);attest(store,"g1-m07",5_000);attest(store,"g1-m08",20*MINUTE);
 const result=await round(store,"g1-m01",["g1-m07","g1-m08"],async input=>{
  verbs.push(`${input.peer.originId} ${input.verb}`);
  if(input.peer.originId==="g1-m07"&&input.verb==="status")return {status:0,answer:{ok:true,result:{...answer(input).answer.result,diskFreeBytes:1_073_741_824}}};
  if(input.verb==="collect"){
   const file=heal.healStorePathsV1(store).audit("g1-m22");mkdirSync(dirname(file),{recursive:true});
   writeFileSync(file,`${JSON.stringify({version:1,atMs:Date.now()-12*MINUTE,healer:"g1-m22",peer:"g1-m08",action:"restart-replica",outcome:"started",notice:{key:"heal.done",params:{},en:"x",de:"x"}})}\\n`);
   attest(store,"g1-m08",2*MINUTE);
   return {status:0,answer:{ok:true,result:{reached:true}}};
  }
  return answer(input);
 });
 expect(verbs).toEqual(["g1-m07 status","g1-m08 status","g1-m07 collect"]);
 const row=result.rows.find(row=>row.peer==="g1-m08")!;
 expect([row.action,row.outcome,row.notice.key]).toEqual(["restart-replica","held","heal.looked-again"]);
 expect(row.notice.de).not.toMatch(/\\{[a-z]+\\}/u);expect(validate("AuditRow",row)).toBe(true);
});

test("a healer whose own records are stale gives no order at all in the round and says so once",async()=>{
 const store=temporary(),verbs:string[]=[];
 attest(store,"g1-m01",1000_000);attest(store,"g1-m08",20*MINUTE);attest(store,"g1-m09",20*MINUTE);
 const result=await round(store,"g1-m01",["g1-m08","g1-m09"],async input=>{verbs.push(input.verb);return answer(input);});
 expect(verbs).toEqual(["status","status"]);
 expect(result.rows.map(row=>[row.action,row.outcome,row.notice.key])).toEqual([["restart-replica","held","heal.blind-own-attest"]]);
 expect(result.rows[0]!.notice.en).toContain("1000 s");
});

test("a healer with fresh records acts when the second look plans the same",async()=>{
 const store=temporary(),verbs:string[]=[];
 attest(store,"g1-m01",5_000);attest(store,"g1-m08",20*MINUTE);
 const result=await round(store,"g1-m01",["g1-m08"],async input=>{verbs.push(input.verb);return answer(input);});
 expect(verbs).toEqual(["status","restart-replica"]);
 expect(result.rows.map(row=>row.outcome)).toEqual(["started","done"]);
});
''')
print('stage, fixture and test written')
