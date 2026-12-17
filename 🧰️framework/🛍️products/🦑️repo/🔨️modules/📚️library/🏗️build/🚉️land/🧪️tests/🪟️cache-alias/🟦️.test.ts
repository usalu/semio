import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {landLinkWorkspaceV1} from "../../🪟️overlay/🟦️.ts";
import {artifactReceiptPathV1} from "../../../../⚡️caching/📦️artifacts/🧾️receipt-path/🟦️.ts";

test("snapshot cache aliases follow the selected machine state, including retained mirrors",async()=>{
 const area=mkdtempSync(join(tmpdir(),"land-cache-")),prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY,shared=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT,db=new Database(":memory:");
 delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 try{for(const row of fixture.cases){const root=join(area,row.id,"root"),overlay=join(area,row.id,"snapshot"),state=join(area,row.id,"state");mkdirSync(overlay,{recursive:true});for(const base of [join(root,".cache"),state]){mkdirSync(join(base,"b/p/m"),{recursive:true});writeFileSync(join(base,"b/p/m/data"),base);}delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;if(row.retained)await landLinkWorkspaceV1(root,overlay);if(row.external)process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;await landLinkWorkspaceV1(root,overlay);const actual=realpathSync(join(overlay,".cache/b/p/m/data")),expected=realpathSync(join(row.external?state:join(root,".cache"),"b/p/m/data"));const oracle=db.query("SELECT ?1 = ?2 AS same").get(actual,expected) as {same:number};expect(oracle.same,row.id).toBe(1);expect(artifactReceiptPathV1(overlay,expected,"products"),row.id).toBe(join(overlay,".cache/b/p/m/data"));if(row.external){const stale=realpathSync(join(root,".cache/b/p/m/data"));expect(artifactReceiptPathV1(overlay,stale,"products"),row.id).toBe(stale);}}}
 finally{if(shared===undefined)delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;else process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=shared;if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;db.close();rmSync(area,{recursive:true,force:true});}
});


test("a foreign cache link is refused before writing through it",async()=>{
 const area=mkdtempSync(join(tmpdir(),"land-cache-guard-")),prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY,shared=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 try{const root=join(area,"root"),overlay=join(area,"snapshot"),state=join(area,"state"),foreign=join(area,"foreign");mkdirSync(root,{recursive:true});mkdirSync(overlay,{recursive:true});mkdirSync(join(state,"b/p/m"),{recursive:true});mkdirSync(foreign,{recursive:true});symlinkSync(foreign,join(overlay,".cache"),"junction");process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;await expect(landLinkWorkspaceV1(root,overlay)).rejects.toThrow("Physical overlay mirror directory required");expect(realpathSync(join(overlay,".cache"))).toBe(realpathSync(foreign));}
 finally{if(shared===undefined)delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;else process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=shared;if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;rmSync(area,{recursive:true,force:true});}
});


test("late Products birth resolves the prebound alias without creating machine state",async()=>{
 const area=mkdtempSync(join(tmpdir(),"land-cache-late-")),prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY,shared=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT,db=new Database(":memory:");
 delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 try{for(const row of fixture.late){const root=join(area,row.id,"root"),overlay=join(area,row.id,"snapshot"),state=join(area,row.id,"state"),physical=join(state,"b/p/m/data"),alias=join(overlay,".cache/b/p/m/data");mkdirSync(join(root,".cache/b/p/m"),{recursive:true});mkdirSync(overlay,{recursive:true});mkdirSync(join(state,"b"),{recursive:true});writeFileSync(join(root,".cache/b/p/m/data"),"old");delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;if(row.retained)await landLinkWorkspaceV1(root,overlay);process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;await landLinkWorkspaceV1(root,overlay);expect(existsSync(join(state,"b/p")),row.id).toBe(false);expect(lstatSync(join(overlay,".cache/b/p/m")).isSymbolicLink(),row.id).toBe(true);expect(artifactReceiptPathV1(overlay,physical,"products"),row.id).toBe(physical);mkdirSync(join(state,"b/p/m"),{recursive:true});writeFileSync(physical,"new");const actual=realpathSync(alias),expected=realpathSync(physical),oracle=db.query("SELECT ?1 = ?2 AS same").get(actual,expected) as {same:number};expect(oracle.same,row.id).toBe(1);expect(artifactReceiptPathV1(overlay,physical,"products"),row.id).toBe(alias);}}
 finally{if(shared===undefined)delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;else process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=shared;if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;db.close();rmSync(area,{recursive:true,force:true});}
});


test("late Products alias refuses foreign parents and physical mounts",async()=>{
 const area=mkdtempSync(join(tmpdir(),"land-cache-nested-")),prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY,shared=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 try{for(const kind of ["parent","mount"]){const root=join(area,kind,"root"),overlay=join(area,kind,"snapshot"),state=join(area,kind,"state"),foreign=join(area,kind,"foreign");mkdirSync(root,{recursive:true});mkdirSync(join(state,"b"),{recursive:true});mkdirSync(join(overlay,".cache/b"),{recursive:true});mkdirSync(foreign,{recursive:true});if(kind==="parent")symlinkSync(foreign,join(overlay,".cache/b/p"),"junction");else mkdirSync(join(overlay,".cache/b/p/m"),{recursive:true});process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;await expect(landLinkWorkspaceV1(root,overlay)).rejects.toThrow(kind==="parent"?"Physical overlay mirror directory required":"Overlay mirror link required");expect(existsSync(foreign)).toBe(true);expect(existsSync(join(state,"b/p"))).toBe(false);}}
 finally{if(shared===undefined)delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;else process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=shared;if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;rmSync(area,{recursive:true,force:true});}
});
