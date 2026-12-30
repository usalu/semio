import {resolve} from "node:path";

const root=resolve("🧰️framework"),missing="leaseTimeout"+"HolderOfV1",matches:string[]=[];
for await(const path of new Bun.Glob("**/*.{ts,mjs,js,rs}").scan({cwd:root})){
 const text=await Bun.file(resolve(root,path)).text();
 if(text.includes(missing))matches.push(path);
}
if(matches.length)throw Error(`Unresolved lease holder references: ${matches.join(", ")}`);
const lease=await import(resolve(root,"🔨️modules/🏃️process/🔒️leases/🟦️.ts"));
const holder=await import(resolve(root,"🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🫳️holders.ts"));
if(typeof lease.ResourceLeaseTimeoutErrorV1!=="function"||typeof holder.realHolderPortsV1.lease!=="function")throw Error("Lease diagnostic closure did not load");
console.log("Lease diagnostic closure loads; no unresolved holder references");
