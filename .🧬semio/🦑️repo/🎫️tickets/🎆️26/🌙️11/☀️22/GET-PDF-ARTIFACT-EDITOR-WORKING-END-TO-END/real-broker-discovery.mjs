import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { readFile, lstat, realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
const require=createRequire(new URL("../../../../../../../package.json",import.meta.url));
const lexer=await import(require.resolve("es-module-lexer"));await lexer.init;
const dummy="https://semio-release.invalid";
/** 🔎️ Identify the built worker only through the emitted bootstrap import graph and its explicit host binding. */
export async function discoverBroker(site, manifest) {
 const root=resolve(site);if(await realpath(root)!==root||(await lstat(root)).isSymbolicLink())throw Error("site must be a physical directory");
 const assets=new Map(manifest.assets.map(a=>[a.url,a]));
 async function checked(path) {
  const item=assets.get(path);if(!item)throw Error(`module not in audited inventory: ${path}`);
  const components=path.slice(1).split('/').map(decodeURIComponent);if(components.some(x=>!x||x==='.'||x==='..'||x.includes('/')||x.includes('\\')))throw Error("invalid path");
  let local=root;for(const c of components){local=join(local,c);if((await lstat(local)).isSymbolicLink())throw Error("symlink in built graph")}
  const bytes=await readFile(local);if(bytes.length!==item.length||createHash('sha256').update(bytes).digest('hex')!==item.sha256)throw Error(`inventory digest mismatch: ${path}`);
  return bytes.toString('utf8');
 }
 const html=await checked('/index.html'),roots=[...html.matchAll(/<(?:script|link)\b[^>]*\b(?:src|href)=["']([^"']+)["'][^>]*>/gi)].map(m=>m[1]);
 const queue=roots.map(r=>new URL(r,dummy)).filter(u=>u.origin===dummy&&u.pathname.endsWith('.js')).map(u=>u.pathname),seen=new Set(),bindings=[];
 while(queue.length){const path=queue.shift();if(seen.has(path))continue;seen.add(path);const text=await checked(path);
  for(const match of text.matchAll(/\bconst\s+pluginModuleStoreWorkerUrl\s*=\s*("(?:[^"\\]|\\.)*")\s*;/g))bindings.push({host:path,worker:JSON.parse(match[1])});
  const [imports]=lexer.parse(text);for(const item of imports){if(!item.n)continue;const u=new URL(item.n,dummy+path);if(u.origin!==dummy||u.search||u.hash)continue;if(u.pathname.endsWith('.js')&&assets.has(u.pathname))queue.push(u.pathname)}
 }
 if(bindings.length!==1)throw Error(`expected one reachable broker binding, found ${bindings.length}`);
 const {host,worker}=bindings[0];if(!worker.startsWith('/')||worker.startsWith('//')||new URL(worker,dummy).origin!==dummy||!worker.endsWith('.js'))throw Error("invalid worker URL");
 const text=await checked(worker),[imports]=lexer.parse(text);const dependencies=[];
 for(const item of imports){if(item.d===-2)continue;if(!item.n)throw Error("nonliteral worker import needs explicit graph proof");const u=new URL(item.n,dummy+worker);if(u.origin!==dummy||u.search||u.hash||!assets.has(u.pathname))throw Error("unowned worker dependency");await checked(u.pathname);dependencies.push(u.pathname)}
 return {host,worker,dependencies,sha256:assets.get(worker).sha256,reachableModules:seen.size};
}
