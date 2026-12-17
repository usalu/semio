import {dirname,join} from "node:path";import {fileURLToPath} from "node:url";import {strict as assert} from "node:assert";
const ticket=dirname(fileURLToPath(import.meta.url)),compiler=join(process.env.HOME,".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
for(let name of ["worker-admission-phase-witness.guarded.patch","replacement-wait-trace.guarded.patch"]){
 let text=await Bun.file(join(ticket,name)).text(),rows=text.split("\n"),overlays=new Map(),file;
 for(let i=0;i<rows.length;i++){
  if(rows[i].startsWith("*** Update File: ")){file=rows[i].slice(17);if(!overlays.has(file))overlays.set(file,await Bun.file(file).text());continue}
  if(rows[i]!=="@@")continue;
  let before=[],after=[];while(++i<rows.length&&!rows[i].startsWith("@@")&&!rows[i].startsWith("*** ")){let r=rows[i];if(!r)continue;if(r[0]!="+")before.push(r.slice(1));if(r[0]!="-")after.push(r.slice(1))}i--;
  let source=overlays.get(file),old=before.join("\n"),replacement=after.join("\n");assert.equal(source.split(old).length,2,"guard mismatch "+file);overlays.set(file,source.replace(old,replacement));
 }
 for(const [file,source] of overlays){let p=Bun.spawn([compiler,"--edition=2021","-Zunpretty=normal","-"],{stdin:"pipe",stdout:"ignore",stderr:"pipe"});p.stdin.write(source);p.stdin.end();let err=await new Response(p.stderr).text(),status=await p.exited;if(status)throw Error(file+" parse: "+err);console.log("pinned parser passed "+file)}
}
