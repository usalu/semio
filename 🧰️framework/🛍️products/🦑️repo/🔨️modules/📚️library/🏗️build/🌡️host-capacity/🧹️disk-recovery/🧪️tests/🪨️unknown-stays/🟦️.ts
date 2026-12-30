/** 🪨️ Contract: the worktree sweep of the disk recovery never removes a folder below the cache root that the ledger does not name, however old and however little room there is; it names it with size and age, and still empties a runaway file of a declared area.
 * @see ../../🔌️real/🟦️.ts */
import{existsSync,lstatSync,mkdirSync,mkdtempSync,rmSync,truncateSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{expect,test}from"bun:test";
import{realDiskWritersV1}from"../../🔌️real/🟦️.ts";
import{meshPolicyV1}from"../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";

test("a person's folder stays below the hard floor and is named, a runaway file of a declared area is emptied",async()=>{
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"recovery-unknown-")),root=join(scratch,"w"),home=join(scratch,"h"),lines:string[]=[];
 try{
  const ledger=join(root,...meshPolicyV1.disk.cacheLedger);mkdirSync(dirname(ledger),{recursive:true});mkdirSync(home,{recursive:true});
  writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache",undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]}},areas:[{id:"t",root:"native",kind:"tree",directory:"t",budget:{bytes:1048576},collect:{unusedAgeMs:86_400_000,quietMs:600_000,custody:"quiet"}}]}));
  const folder=join(root,".cache","live-tree"),file=join(folder,"data"),journal=join(root,".cache","t","history.journal"),old=new Date(Date.now()-400*86_400_000);
  mkdirSync(folder,{recursive:true});writeFileSync(file,Buffer.alloc(9000,1));utimesSync(file,old,old);utimesSync(folder,old,old);
  mkdirSync(dirname(journal),{recursive:true});writeFileSync(journal,"x");truncateSync(journal,104_857_600);
  const writer=realDiskWritersV1({workspace:root,home,tmp:join(scratch,"tmp"),uid:process.getuid?.()??0,environment:{HOME:home},free:()=>1,report:(line:string)=>{lines.push(line);}} as never).find(item=>item.row.id==="worktree-cache-sweep")!;
  await writer.collect!({needBytes:1});
  expect(existsSync(file),"the person's folder stays").toBe(true);
  expect(lstatSync(journal).size).toBe(0);
  const named=lines.filter(line=>line.includes("unknown-folder/live-tree ("));
  expect(named).toHaveLength(1);expect(named[0]).toMatch(/last used (399|400) days ago/u);expect(named[0]).toMatch(/zuletzt vor (399|400) Tagen/u);
 }finally{rmSync(scratch,{recursive:true,force:true});}
},60_000);

test("a naming that throws still returns what the sweep freed and says so in one line",async()=>{
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"recovery-unknown-")),root=join(scratch,"w"),home=join(scratch,"h"),lines:string[]=[];
 try{
  const ledger=join(root,...meshPolicyV1.disk.cacheLedger);mkdirSync(dirname(ledger),{recursive:true});mkdirSync(home,{recursive:true});
  writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache",undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]}},areas:[{id:"t",root:"native",kind:"tree",directory:"t",budget:{bytes:1048576},collect:{unusedAgeMs:86_400_000,quietMs:600_000,custody:"quiet"}}]}));
  const journal=join(root,".cache","t","history.journal");mkdirSync(dirname(journal),{recursive:true});writeFileSync(journal,Buffer.alloc(8_388_608,1));
  let free=1;const writer=realDiskWritersV1({workspace:root,home,tmp:join(scratch,"tmp"),uid:process.getuid?.()??0,environment:{HOME:home},free:()=>lstatSync(journal).size===0?free+8_388_608:free,report:(line:string)=>{lines.push(line);},unknown:async()=>{throw Error("no room left");}} as never).find(item=>item.row.id==="worktree-cache-sweep")!;
  expect(await writer.collect!({needBytes:1})).toBe(8_388_608);
  expect(lines.filter(line=>line.includes("no room left"))).toHaveLength(1);
 }finally{rmSync(scratch,{recursive:true,force:true});}
},60_000);
