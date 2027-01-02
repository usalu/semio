/** 🏠️ Contract: a state directory of the machine goes only when the record beside it names a checkout that does not exist any more; not mounted, renamed, unreadable, replaced or unknown never read as gone. Every verdict equals an independent Python reading of the same disk.
 * @see ../../🟦️.ts
 * @see ../../🏷️record/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {machineStateRootProofV1,orphanStateRootProofV1,realOrphanStateRootPortsV1,sweepOrphanStateRootsV1} from "../../🟦️.ts";
import {recordMachineStateCheckoutV1} from "../../🏷️record/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const DAY=86_400_000,python=testPythonV1()??"python3",model=`import json,os,sys
path=sys.argv[1]
def out():
    try: record=json.load(open(path+".checkout",encoding="utf-8")); root=record["root"]; record["dev"]; record["ino"]
    except Exception: return "unproven"
    if any(root==p or root.startswith(p+"/") for p in ("/Volumes","/mnt","/media","/run/media","/net","/Network")): return "unproven"
    try:
        if os.path.isdir(root) and os.stat(root): return "present"
        os.stat(root); return "unproven"
    except FileNotFoundError: pass
    except OSError: return "unproven"
    parent=os.path.dirname(root)
    while True:
        try: row=os.stat(parent); break
        except FileNotFoundError: parent=os.path.dirname(parent)
        except OSError: return "unproven"
    if row.st_dev!=record["dev"]: return "unproven"
    try: names=os.listdir(os.path.dirname(root))
    except FileNotFoundError: return "gone"
    except OSError: return "present"
    return "present" if any(os.path.isdir(os.path.join(os.path.dirname(root),n)) and os.stat(os.path.join(os.path.dirname(root),n)).st_ino==record["ino"] for n in names) else "gone"
print(out())`;
const world=()=>{
 const home=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"state-"))),base=join(home,"Library","Caches","semio","state"),place=join(home,"work"),checkout=join(place,"repo"),state=join(base,"deadbeef");
 mkdirSync(state,{recursive:true});mkdirSync(checkout,{recursive:true});writeFileSync(join(state,"data"),"x");
 return{home,base,place,checkout,state,record:()=>recordMachineStateCheckoutV1(state,checkout,home),rewrite:(over:object)=>writeFileSync(state+".checkout",JSON.stringify({...JSON.parse(readFileSync(state+".checkout","utf8")),...over}))};
};
type World=ReturnType<typeof world>;
const cases:readonly Readonly<{name:string;proof:"gone"|"present"|"unproven";change(w:World):void;restore?(w:World):void}>[]=[
 {name:"no record",proof:"unproven",change:()=>{}},
 {name:"the checkout stands",proof:"present",change:w=>w.record()},
 {name:"the checkout is deleted",proof:"gone",change:w=>{w.record();rmSync(w.checkout,{recursive:true});}},
 {name:"a new checkout at the same path uses the same state",proof:"present",change:w=>{w.record();rmSync(w.checkout,{recursive:true});mkdirSync(join(w.place,"other"));mkdirSync(w.checkout);}},
 {name:"the checkout is renamed",proof:"present",change:w=>{w.record();renameSync(w.checkout,join(w.place,"repo-old"));}},
 {name:"the checkout lies on a disk that is not mounted",proof:"unproven",change:w=>{w.record();w.rewrite({root:"/Volumes/semio-test-absent/repo"});}},
 {name:"another volume stands there now",proof:"unproven",change:w=>{w.record();w.rewrite({root:join(w.place,"vanished"),dev:statSync(w.place).dev+1});}},
 {name:"its folder may not be entered just now",proof:"unproven",change:w=>{w.record();chmodSync(w.place,0o000);},restore:w=>chmodSync(w.place,0o700)},
 {name:"its folder may be entered but not listed, so a new name cannot be ruled out",proof:"present",change:w=>{w.record();rmSync(w.checkout,{recursive:true});chmodSync(w.place,0o100);},restore:w=>chmodSync(w.place,0o700)},
 {name:"a file stands where the checkout was",proof:"unproven",change:w=>{w.record();rmSync(w.checkout,{recursive:true});writeFileSync(w.checkout,"x");}},
 {name:"the record is broken",proof:"unproven",change:w=>writeFileSync(w.state+".checkout","{")},
];

test.skipIf(process.platform==="win32"||process.getuid?.()===0)("every kind of absence, and only a proven one removes, after a week without a write",async()=>{
 for(const row of cases){
  const w=world();
  try{
   row.change(w);
   const run=spawnSync(python,["-I","-c",model,w.state],{encoding:"utf8",timeout:20000});
   expect(run.status,run.stderr).toBe(0);expect(run.stdout.trim(),"python: "+row.name).toBe(row.proof);
   expect(machineStateRootProofV1(w.state),row.name).toBe(row.proof);
   const sweep=async(days:number)=>{const ports={...realOrphanStateRootPortsV1({home:w.home,checkout:w.home}),commands:async()=>[],now:()=>Date.now()+days*DAY};return(await sweepOrphanStateRootsV1(ports,{dryRun:false})).find(one=>one.root===w.state);};
   expect((await sweep(6))?.reason,row.name+", six days").toBe("young");expect(existsSync(w.state)).toBe(true);
   const last=await sweep(8);
   expect(last?.result,row.name+", eight days").toBe(row.proof==="gone"?"removed":"kept");
   expect(existsSync(w.state),row.name).toBe(row.proof!=="gone");
   if(row.proof==="gone")expect(existsSync(w.state+".checkout")).toBe(false);
  }finally{row.restore?.(w);rmSync(w.home,{recursive:true,force:true});}
 }
},60_000);

test.skipIf(process.platform==="win32"||process.getuid?.()===0)("a retired lane store whose checkout may not be read just now is not proven gone either",()=>{
 const w=world(),store=join(w.home,".l-old"),identity=statSync(w.checkout);
 try{
  mkdirSync(join(store,"1a2b"),{recursive:true});writeFileSync(join(store,"1a2b.checkout"),JSON.stringify({version:1,root:join(w.place,"repo"),dev:identity.dev,ino:identity.ino}));
  expect(orphanStateRootProofV1(store)).toBe("present");
  chmodSync(w.place,0o000);expect(orphanStateRootProofV1(store)).toBe("unproven");chmodSync(w.place,0o700);
  rmSync(w.checkout,{recursive:true});expect(orphanStateRootProofV1(store)).toBe("gone");
  mkdirSync(join(store,"1a2b","s"));writeFileSync(join(store,"1a2b","s","x.receipt.json"),JSON.stringify({liveRoot:join(w.place,"repo")}));
  expect(orphanStateRootProofV1(store)).toBe("gone");
  chmodSync(w.place,0o000);expect(orphanStateRootProofV1(store)).toBe("unproven");
 }finally{chmodSync(w.place,0o700);rmSync(w.home,{recursive:true,force:true});}
});

test("the record is written for the machine's own state folder only, and every kind of folder needs a proof",()=>{
 const w=world(),elsewhere=join(w.home,"declared");
 try{mkdirSync(elsewhere);recordMachineStateCheckoutV1(elsewhere,w.checkout,w.home);expect(existsSync(elsewhere+".checkout")).toBe(false);w.record();expect(JSON.parse(readFileSync(w.state+".checkout","utf8")).root).toBe(w.checkout);}
 finally{rmSync(w.home,{recursive:true,force:true});}
 expect(schema.policy.bases.every(row=>row.proof)).toBe(true);
});
