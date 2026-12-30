import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { path, preimage, postimage, source } from "./ifc-edition-session-epoch-shadow.ts";
const root=dirname(path), generated=resolve(import.meta.dirname,"🗑️generated"), destination=resolve(process.argv[2]!);
assert.ok(destination.startsWith(generated+sep));
const sha=(data:Uint8Array|string)=>createHash("sha256").update(data).digest("hex");
const inventory=()=>{const result:{path:string;sha256:string}[]=[];function visit(dir:string){for(const e of readdirSync(dir,{withFileTypes:true}).sort((a,b)=>a.name.localeCompare(b.name))){const f=join(dir,e.name);if(e.isDirectory())visit(f);else if(e.isFile())result.push({path:relative(root,f),sha256:sha(readFileSync(f))});else throw Error("nonregular prototype input");}}visit(root);return result;};
const before=inventory(); assert.equal(sha(readFileSync(path)),preimage); assert.equal(sha(source),postimage);
const build=Bun.build.bind(Bun), observed=new Map<string,string>(), namespaces=new Set<string>(); let hits=0;
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"epoch-shadow",setup(builder){builder.onLoad({filter:/.*/u},args=>{namespaces.add(args.namespace);if(args.namespace==="file"){const file=resolve(args.path), digest=sha(readFileSync(file)), previous=observed.get(file);if(previous!==undefined)assert.equal(digest,previous);else observed.set(file,digest);}if(resolve(args.path)!==path)return;hits++;return {contents:source,loader:"ts",resolveDir:root};});}}]});
try { await import(pathToFileURL(join(root,"build.ts")).href); } finally { Bun.build=build; }
assert.ok(hits>0); assert.deepEqual(inventory(),before); assert.equal(sha(readFileSync(path)),preimage);
for(const [file,digest] of observed)assert.equal(sha(readFileSync(file)),digest);
const modules=[...observed].map(([file,digest])=>({file:relative(process.cwd(),file),sha256:digest})).sort((a,b)=>a.file.localeCompare(b.file));
const assets=readdirSync(destination).sort().map(name=>({name,sha256:sha(readFileSync(join(destination,name)))}));
console.log(JSON.stringify({kind:"epoch-candidate",preimage,postimage,hits,prototypeFiles:before.length,prototypeDigest:sha(JSON.stringify(before)),moduleCount:modules.length,moduleDigest:sha(JSON.stringify(modules)),namespaces:[...namespaces].sort(),assets}));
