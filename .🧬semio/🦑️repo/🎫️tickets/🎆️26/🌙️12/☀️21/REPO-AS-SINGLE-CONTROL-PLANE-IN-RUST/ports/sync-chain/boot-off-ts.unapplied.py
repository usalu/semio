import sys,json
T,phase=sys.argv[1],sys.argv[2]
E=T+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/"
def load(p): return open(p,encoding="utf-8").read()
def save(p,t): open(p,"w",encoding="utf-8").write(t)
def sub(t,a,b,n=1):
    assert t.count(a)==n,(a[:90],t.count(a)); return t.replace(a,b)
if phase=="cases":
    save(E+"🧪️tests/🧫️fixtures/🔇️sync-off.json",'''[
 {"name": "a newer proven program of the store stays there while sync is off", "act": "adopt", "sync": "off", "installed": "old", "expect": {"installed": "old", "marked": false}},
 {"name": "the same program is fetched while sync is on", "act": "adopt", "sync": "on", "installed": "old", "expect": {"installed": "offered", "marked": false}},
 {"name": "sync switched off between reading the store and installing", "act": "adopt", "sync": "off-after-first-look", "installed": "old", "expect": {"installed": "old", "marked": false}},
 {"name": "a missing program is not fetched while sync is off", "act": "gate", "sync": "off", "installed": "missing", "expect": {"installed": "missing", "marked": false, "says": true}},
 {"name": "a missing program is fetched while sync is on", "act": "gate", "sync": "on", "installed": "missing", "expect": {"installed": "offered", "marked": false}},
 {"name": "an own program that ran healthy long enough is not marked while sync is off", "act": "promote", "sync": "off", "installed": "offered", "expect": {"installed": "offered", "marked": false}},
 {"name": "it is marked while sync is on", "act": "promote", "sync": "on", "installed": "offered", "expect": {"installed": "offered", "marked": true}},
 {"name": "sync switched off between check and mark", "act": "promote", "sync": "off-after-first-look", "installed": "offered", "expect": {"installed": "offered", "marked": false}}
]
''')
    p=E+"🧬️schema/🔣️.json";t=load(p)
    key='"definitions": {' if '"definitions": {' in t else '"$defs": {'
    i=t.index(key)+len(key)
    t=t[:i]+'\n  "SyncOffCases": {"description": "EN: what the boot program may do with the store while the sync switch is off: it fetches no daemon program and marks none as proven; it reads the switch again right before a write. DE: was das Boot-Programm bei ausgeschalteter Synchronisation mit dem Store tun darf: es holt kein Daemon-Programm und markiert keines als bewährt; vor einem Schreiben liest es den Schalter erneut.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "act", "sync", "installed", "expect"], "properties": {"name": {"type": "string"}, "act": {"enum": ["adopt", "gate", "promote"]}, "sync": {"enum": ["on", "off", "off-after-first-look"]}, "installed": {"enum": ["old", "missing", "offered"]}, "expect": {"type": "object", "additionalProperties": false, "required": ["installed", "marked"], "properties": {"installed": {"enum": ["old", "missing", "offered"]}, "marked": {"type": "boolean"}, "says": {"type": "boolean"}}}}}},'+t[i:]
    json.loads(t);save(p,t)
    save(E+"🧪️tests/🔇️sync-off.ts",'''/** 🔇️ The cases of `🔇️sync-off.json`: with the sync switch off the boot program fetches no daemon program and marks none.
 * @see ./🧫️fixtures/🔇️sync-off.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,existsSync,mkdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {adoptNativeV1,bootSyncOnV1,gateNativeV1,limitsV1,nativeFileV1,nativeRecordsV1,promoteNativeV1,promoteVerifiedNativeV1,publishNativeV1,targetV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🧫️fixtures/🔇️sync-off.json" with {type:"json"};
import {cleanEnvironment,put,reporting,sandbox,scratch,sha} from "./🧰️support.ts";

afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the shared cases fit their schema",()=>{
 expect(new Ajv({strict:false}).validate({type:"array",items:((schema as any).definitions??(schema as any).$defs).SyncOffCases.items},cases)).toBe(true);
});

for(const row of cases)test.skipIf(process.platform==="win32")(row.name,async()=>{
 const box=sandbox("sync-off",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=nativeFileV1(box.entry);
 const old=reporting(null,counter,"# old"),offered=reporting(null,counter,"# offered"),source=join(box.base,"offered");
 writeFileSync(source,offered);chmodSync(source,0o755);
 publishNativeV1(box.store,source,{publisher:"other",nowMs:Date.now()-3_600_000});
 if(row.act!=="promote")promoteNativeV1(box.store,{flight:"test"});
 if(row.installed!=="missing"){mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.installed==="old"?old:offered);chmodSync(file,0o755);const long=new Date(Date.now()-7_200_000);utimesSync(file,long,long);}
 const switched=(enabled:boolean):void=>put(box.repo,".cache/f/sync.json",JSON.stringify({version:1,enabled}));
 switched(row.sync!=="off");
 const on=():boolean=>{const answer=bootSyncOnV1(box.repo);if(row.sync==="off-after-first-look")switched(false);return answer;},lines:string[]=[],say=(line:string):void=>{lines.push(line);};
 if(row.act==="adopt")await adoptNativeV1(box.entry,box.store,environment,limits,say,on);
 else if(row.act==="gate")await gateNativeV1(box.entry,box.store,environment,limits,say,on);
 else await promoteVerifiedNativeV1(box.store,{launched:sha(offered),uptimeMs:10,rebaselineAgeMs:null,healthy:true,flight:"test",milliseconds:limits.storeMs,policy:{promotionDwellMilliseconds:1},on});
 const installed=!existsSync(file)?"missing":readFileSync(file,"utf8")===offered?"offered":"old";
 expect<unknown>({installed,marked:row.act==="promote"&&nativeRecordsV1(box.store,targetV1())[0]!.promoted,...row.expect.says===undefined?{}:{says:lines.some(line=>line.includes(" / "))}}).toEqual(row.expect);
},60_000);
''')
else:
    p=E+"🟨️.mjs";t=load(p)
    t=sub(t,"gateNativeV1(context.entry,context.storeRoot(),environment,context.limits,context.say).then(","gateNativeV1(context.entry,context.storeRoot(),environment,context.limits,context.say,()=>bootSyncOnV1(context.root)).then(")
    t=sub(t,"milliseconds:context.limits.storeMs,policy:{promotionDwellMilliseconds:context.limits.promotionDwellMs}})","milliseconds:context.limits.storeMs,policy:{promotionDwellMilliseconds:context.limits.promotionDwellMs},on:()=>bootSyncOnV1(context.worktree)})")
    a=t.index("function takeoverV1(");b=t.index("\n}\n",a);seg=t[a:b]
    seg=sub(seg,"rebaselineHoldMaximumMilliseconds:context.limits.","rebaselineHoldMaximumMilliseconds:context.limits.")
    i=seg.index("upgradeNativeFromStoreV1(context.entry,store");depth=0;j=seg.index("(",i)
    for k in range(j,len(seg)):
        depth+={"(":1,")":-1}.get(seg[k],0)
        if depth==0: break
    seg=seg[:k]+",()=>bootSyncOnV1(context.worktree)"+seg[k:]
    t=t[:a]+seg+t[b:]
    t=sub(t,"flight,milliseconds,nowMs=Date.now(),policy=nativePublicationV1}){\n if(typeof launched!==\"string\")return false;","flight,milliseconds,nowMs=Date.now(),policy=nativePublicationV1,on=()=>true}){\n if(typeof launched!==\"string\"||!on())return false;")
    t=sub(t," const file=join(row.directory,nativePublicationV1.promotion.file),part=`${file}.${process.pid}.tmp`;\n try{await timed("," if(!on())return false;\n const file=join(row.directory,nativePublicationV1.promotion.file),part=`${file}.${process.pid}.tmp`;\n try{await timed(")
    t=sub(t,"nowMs=Date.now(),hold=undefined){\n const target","nowMs=Date.now(),hold=undefined,on=()=>true){\n if(!on())return {action:\"none\",digest:null};\n const target")
    t=sub(t," return stageNativeV1(entry,payload,environment,limits,say,{"," if(!on())return {action:\"none\",digest:null};\n return stageNativeV1(entry,payload,environment,limits,say,{")
    t=sub(t,"export async function adoptNativeV1(entry,store,environment,limits,say=()=>{}){","export async function adoptNativeV1(entry,store,environment,limits,say=()=>{},on=()=>true){")
    t=sub(t,"upgradeNativeFromStoreV1(entry,store,environment,limits,say)).action;}","upgradeNativeFromStoreV1(entry,store,environment,limits,say,Date.now(),undefined,on)).action;}")
    t=sub(t,"export async function gateNativeV1(entry,store,environment,limits,say=()=>{}){","export async function gateNativeV1(entry,store,environment,limits,say=()=>{},on=()=>true){")
    t=sub(t,"if(present===undefined){\n","if(present===undefined){\n  const off=()=>{say(\"The native binary is missing and synchronization is switched off on this machine, so none is fetched from the store / Die native Binärdatei fehlt und die Synchronisation ist auf dieser Maschine ausgeschaltet, daher wird keine aus dem Store geholt\");return false;};\n  if(!on())return off();\n")
    t=sub(t,"upgradeNativeFromStoreV1(entry,store,environment,limits,say)).action===\"staged\")return true;","upgradeNativeFromStoreV1(entry,store,environment,limits,say,Date.now(),undefined,on)).action===\"staged\")return true;")
    t=sub(t,"  const part=`${file}.${randomBytes(4).toString(\"hex\")}.part`;","  if(!on())return off();\n  const part=`${file}.${randomBytes(4).toString(\"hex\")}.part`;")
    t=sub(t,"await stepped(\"adopt-native\",()=>adoptNativeV1(entry,context.storeRoot(),environment,limits,say),\"none\");","await stepped(\"adopt-native\",()=>adoptNativeV1(entry,context.storeRoot(),environment,limits,say,()=>bootSyncOnV1(root)),\"none\");")
    t=sub(t,"()=>gateNativeV1(entry,context.storeRoot(),environment,limits,say),false)","()=>gateNativeV1(entry,context.storeRoot(),environment,limits,say,()=>bootSyncOnV1(root)),false)")
    save(p,t)
    p=E+"🟨️.d.mts";t=load(p)
    lines=t.split("\n")
    for n,l in enumerate(lines):
        if l.startswith("export function promoteVerifiedNativeV1("): lines[n]=sub(l,"nowMs?: number; policy?","nowMs?: number; on?: () => boolean; policy?")
        elif l.startswith("export function upgradeNativeFromStoreV1("): i=l.rindex("): Promise"); lines[n]=l[:i]+", on?: () => boolean"+l[i:]
        elif l.startswith(("export function adoptNativeV1(","export function gateNativeV1(")): lines[n]=sub(l,"say?: (line: string) => void)","say?: (line: string) => void, on?: () => boolean)")
    save(p,"\n".join(lines))
