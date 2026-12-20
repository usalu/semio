/** ✅️ Compares the given paths between the coordinator and workers through the gate verb `read`. Usage: bun worker-disk-verify.ts <worktree> <origins,comma> <file with one path a line> */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
const [worktree,list,listing]=process.argv.slice(2),paths=readFileSync(listing!,"utf8").split("\n").filter(Boolean),mesh=join(process.env.HOME!,"Library/Application Support/semio/fleet/mesh/mesh.sh");
const own=Object.fromEntries(paths.map(path=>[path,createHash("sha256").update(readFileSync(join(worktree!,path))).digest("hex")]));
for(const origin of list!.split(",")){
 const run=spawnSync(mesh,["call",origin,"read"],{input:JSON.stringify({paths}),encoding:"utf8",timeout:200000,maxBuffer:1<<26});
 let rows:any[]=[];try{rows=JSON.parse(run.stdout.trim().split("\n").at(-1)!).result.rows;}catch{console.log(origin,"no answer");continue;}
 const got=Object.fromEntries(rows.map(row=>[row.path,row.sha256]));
 console.log(origin,paths.map(path=>got[path]===own[path]?"=":got[path]===undefined?"?":"X").join(""));
}
