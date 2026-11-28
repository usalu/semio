import fs from "node:fs";
const counts:Record<string,number>={};
for(const name of ["statSync","lstatSync","existsSync","accessSync","readdirSync","readFileSync","realpathSync","openSync"] as const){const original=(fs as any)[name];(fs as any)[name]=function(...args:unknown[]){counts[name]=(counts[name]??0)+1;return original.apply(this,args);};}
process.on("exit",()=>console.log("[DEBUG] syscalls",JSON.stringify(counts)));
await import("./heap-attrib-owners.ts");
