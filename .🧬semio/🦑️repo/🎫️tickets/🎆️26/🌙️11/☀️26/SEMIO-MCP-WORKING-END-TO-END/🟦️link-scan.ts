/** 🔗️ Imports every library module under the given roots (tests and entry scripts excluded) and prints each link failure (missing export, missing module) once, so a half-replayed tree shows all its seams in one pass. */
import {readdirSync,statSync} from "node:fs";
import {join} from "node:path";
process.exit=((code?:number)=>{throw Error("exit "+code);}) as never;
process.on("uncaughtException",()=>{});process.on("unhandledRejection",()=>{});
const root=process.cwd(),files:string[]=[],seen=new Set<string>();
const walk=(dir:string):void=>{for(const name of readdirSync(dir)){if(name==="node_modules"||name.startsWith(".")||name.includes("🧪️tests")||name.includes("🧪️vitest"))continue;const p=join(dir,name),s=statSync(p);if(s.isDirectory())walk(p);else if(/^🟦️\.ts$|^🟨️\.mjs$/u.test(name))files.push(p);}};
for(const r of process.argv.slice(2))walk(join(root,r));
for(const file of files){try{await Promise.race([import(file),new Promise(resolve=>setTimeout(resolve,3000))]);}catch(error){const text=String(error instanceof Error?error.message:error).split("\n")[0]!;if(/Export named|Cannot find module|not found in module|SyntaxError/u.test(text)&&!seen.has(text)){seen.add(text);console.log(text.replace(root+"/",""));}}}
console.error(`scanned ${files.length}`);
process.exit(0);
