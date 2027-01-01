/** 🎭️ Rehearses the day of change on a copy of the real board: lists it with the code of live, moves every `<origin>.jsonl` into its folder and leaves the closing mark, lists it with the code of the stage and compares ids, order, rows and warnings; then one more entry must rewrite one file below 50 KB, and the code of live must refuse the closed board. Usage: board-rehearsal.ts <copy of a checkout with .🧬semio/🦑️repo/🚧️blockers> <live blockers module> <staged blockers module>. Writes only into the copy.
 * @see ./board-in-small-files-day-of-change.md */
import {mkdirSync,readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const [root,live,stage]=process.argv.slice(-3) as [string,string,string];
if(root.startsWith("/Users/ueli/Documents/semio"))throw Error("a copy is needed, never the checkout");
const load=async(module:string)=>(await import(join(module,"🗄️store","🟦️.ts"))).Blockers,Old=await load(live),New=await load(stage),now=Date.now();
const timed=<T>(name:string,work:()=>T):T=>{const start=performance.now(),value=work();console.log(name,Math.round(performance.now()-start),"ms");return value;};
const before=timed("list, code of live",()=>new Old(root,"g1-server").list({},now)),folder=new Old(root,"g1-server").directory as string;
for(const file of readdirSync(folder).filter(name=>name.endsWith(".jsonl"))){
 const origin=file.slice(0,-6),last=readFileSync(join(folder,file),"utf8").split("\n").length-1;
 mkdirSync(join(folder,origin));renameSync(join(folder,file),join(folder,origin,"00000001.jsonl"));
 writeFileSync(join(folder,file),`closed ${last}\nEN: The entries of this machine lie in the folder ${origin}/. This repo is too old to read them.\nDE: Die Einträge dieser Maschine liegen im Ordner ${origin}/. Dieses repo ist zu alt, um sie zu lesen.\n`);
}
const after=timed("list, code of the stage",()=>new New(root,"g1-server").list({},now));
console.log("rows",before.blockers.length,after.blockers.length,"equal",JSON.stringify(before.blockers)===JSON.stringify(after.blockers),"warnings",before.warnings.length,after.warnings.length);
const sizes=()=>new Map((readdirSync(folder,{recursive:true}) as string[]).filter(name=>name.endsWith(".jsonl")).map(name=>[name,statSync(join(folder,name)).mtimeMs])),held=sizes();
const made=timed("one more entry",()=>new New(root,"g1-server").report({agent:"rehearsal",summary:"Rehearsal of the day of change zzz",category:"other",severity:"friction",suggestion:{summary:"none",kind:"process",scope:"local"}}));
console.log("new id",made.blocker.id,"rewritten",[...sizes()].filter(([name,at])=>held.get(name)!==at).map(([name])=>`${name} ${statSync(join(folder,name)).size} bytes`));
try{new Old(root,"g1-server").list({},now);console.log("code of live: LISTED, that is wrong");process.exitCode=1;}catch(error){console.log("code of live refuses:",(error as Error).message.slice(0,140));}
if(JSON.stringify(before.blockers)!==JSON.stringify(after.blockers)||after.warnings.length!==before.warnings.length)process.exitCode=1;
