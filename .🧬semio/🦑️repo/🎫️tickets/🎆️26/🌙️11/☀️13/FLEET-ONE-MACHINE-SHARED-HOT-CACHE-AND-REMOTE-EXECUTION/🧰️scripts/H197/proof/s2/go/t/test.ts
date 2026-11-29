import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";

const root=(()=>{let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel"))&&dirname(d)!==d)d=dirname(d);return d;})();
const staged:Record<string,string>=JSON.parse(readFileSync(join(import.meta.dir,"staged.json"),"utf8"));
const goTool=["go",join(homedir(),".local","bin","go")].find(candidate=>spawnSync(candidate,["version"]).status===0);
const modules="🧰️framework/🛍️products/🦑️repo/🔨️modules",moduleDirectory=modules+"/🎫️tickets/📦️packages/🐹️go";

test("the staged Go sources and cases of the tickets module (ticket_close purges the whole generated folder it closes) compile and pass in a copy of the module and its local replacements where the staged files replace their live twins",async()=>{
 expect(goTool,"this worker has no go").toBeDefined();
 const world=realpathSync(mkdtempSync(join(tmpdir(),"h197-go-")));
 try{
  const owners=new Set<string>([modules+"/🎫️tickets"]);
  for(const line of readFileSync(join(root,moduleDirectory,"go.mod"),"utf8").split("\n")){
   const target=/=>\s*(\.\.[^\s]*)/u.exec(line)?.[1];
   if(target===undefined)continue;
   const absolute=resolve(join(root,moduleDirectory),target),relative=absolute.slice(root.length+1).split("/");
   owners.add(relative.slice(0,relative.indexOf("📦️packages")).join("/"));
  }
  for(const owner of owners)cpSync(join(root,owner),join(world,owner),{recursive:true,filter:path=>!/\/(node_modules|\.git|target)(\/|$)/u.test(path)});
  for(const[live,proof]of Object.entries(staged)){mkdirSync(dirname(join(world,live)),{recursive:true});copyFileSync(join(root,proof),join(world,live));}
  const {canonicalGoPlan}=await import(join(root,modules,"📚️library/🧪️testing/🐹️go-plan/🟦️.ts"));
  const plan=canonicalGoPlan(join(world,moduleDirectory)),overlay=join(world,"overlay.json");
  console.log("H197-GO owners "+owners.size+", staged files "+Object.keys(staged).length+", overlay entries "+Object.keys(plan.replacements).length+", packages "+JSON.stringify(plan.packages)+", "+String(spawnSync(goTool!,["version"]).stdout).trim());
  writeFileSync(overlay,JSON.stringify({Replace:plan.replacements}));
  const run=spawnSync(goTool!,["test","-overlay",overlay,"-count=1","-run","Purge|LiveTicketWriters","-v",...(plan.packages as string[])],{cwd:join(world,moduleDirectory),encoding:"utf8",timeout:1500000,env:{...process.env,GOFLAGS:"-mod=mod",GOPROXY:"off"}});
  const output=run.stdout+run.stderr;
  console.log("H197-GO status="+run.status+" "+output.slice(-4000));
  expect(run.status,output.slice(-1500)).toBe(0);
  for(const name of["TestPurgeOfTheClosingTicketTakesRecentOutputButNeverWhatARegisteredWriterHolds","TestPurgeReproducesEveryFrozenPlanFromRealFiles","TestLiveTicketWritersReadsTheRegistryTheDriversWrite"])expect(output).toContain("--- PASS: "+name);
 }finally{rmSync(world,{recursive:true,force:true});}
},1600000);
