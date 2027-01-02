import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-pane-patch-roster-stage/",generated),review=JSON.parse(readFileSync(new URL("review.json",dir),"utf8"));
const source=(suffix:string)=>{const row=review.changes.find((r:any)=>r.path.endsWith(suffix)),s=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);return s};
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
const load=async()=>{const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root,patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;const wire=source("🧱️worker-wire/🪟️mount/🟦️.ts").replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patch),helper=source("pane-patch-roster.ts");return {...await import(compile(wire)),...await import(compile(helper))}};
const mount=(id:string)=>({session:"s",sequence:1,type:"mount",windowId:id,kind:"outline",incarnation:"i"});
const roster=(...ids:string[])=>({windows:ids.map(id=>({id,windowKindId:"outline"}))}),observed=(...ids:string[])=>new Map(ids.map(id=>[id,"outline"]));
const kinds=new Set(["outline"]),surfaces=new Set(["panel"]);
test("captures exact receiver facts and repeats after roster replacement",async()=>{
 const {MountReceiver,snapshotPanePatchMounts}=await load(),receiver=new MountReceiver("s",async()=>{});await receiver.receive(mount("a"));
 const a=snapshotPanePatchMounts(receiver,roster("a"),observed("a"),kinds,surfaces);expect(a).toEqual([mount("a")]);expect(Object.isFrozen(a)).toBe(true);
 await receiver.receive({...mount("a"),sequence:2,type:"close"});await receiver.receive(mount("b"));
 expect(snapshotPanePatchMounts(receiver,roster("b"),observed("b"),kinds,surfaces)).toEqual([mount("b")]);expect(a).toEqual([mount("a")]);
});
test("pending close and missing or inconsistent roster fail closed",async()=>{
 const {MountReceiver,snapshotPanePatchMounts}=await load();let release!:()=>void;const receiver=new MountReceiver("s",()=>new Promise<void>(r=>release=r));await receiver.receive(mount("a"));
 expect(()=>snapshotPanePatchMounts(receiver,roster(),observed(),kinds,surfaces)).toThrow();
 expect(()=>snapshotPanePatchMounts(receiver,roster("a","a"),observed("a"),kinds,surfaces)).toThrow();
 expect(()=>snapshotPanePatchMounts(receiver,roster("a"),observed("a"),kinds,new Set(["a"]))).toThrow();
 const closing=receiver.receive({...mount("a"),type:"close",sequence:2});await Promise.resolve();expect(()=>receiver.snapshotCurrent()).toThrow();release();await closing;expect(receiver.snapshotCurrent()).toEqual([]);
});
test("session provider stays false and checks stable owner and roster",()=>{const state=source("🧷️actor-reservation/🗃️state/🟦️.ts");expect(state).toContain("PANE_PATCH_ROSTER_ENABLED: boolean = false");expect(state).toContain("this.lifetime !== lifetime");expect(state).toContain("this.currentWindowRoster() !== roster");expect(state).toContain("this.observedWindows !== observed");});

test("language-neutral roster vectors agree with SQLite",async()=>{
 const {MountReceiver,snapshotPanePatchMounts}=await load(),{Database}=await import("bun:sqlite"),db=new Database(),vectors=JSON.parse(readFileSync(new URL("bim-pane-patch-roster.vectors.json",import.meta.url),"utf8"));
 db.run("create table windows(id text primary key)");db.run("create table mounts(id text primary key)");
 for(const row of vectors){db.run("delete from windows");db.run("delete from mounts");for(const id of row.roster)db.query("insert into windows values (?)").run(id);for(const id of row.active)db.query("insert into mounts values (?)").run(id);const sql=db.query("select not exists(select 1 from mounts where id not in (select id from windows)) as ok").get() as any;
  const receiver=new MountReceiver("s",async()=>{});for(const id of row.active)await receiver.receive(mount(id));let ok=true;try{snapshotPanePatchMounts(receiver,roster(...row.roster),observed(...row.roster),kinds,surfaces)}catch{ok=false}expect(ok).toBe(row.ok);expect(Boolean(sql.ok)).toBe(row.ok);
 }db.close();
});
