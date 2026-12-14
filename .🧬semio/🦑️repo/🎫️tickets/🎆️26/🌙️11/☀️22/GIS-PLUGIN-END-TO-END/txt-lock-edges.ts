import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt";
const any = base + "/🏅️standards/🔖️utf-8/🪆️subsets/✳️any";
const names = ["editor", "viewer"].map(x => "semio-s-artifact-stdio-txt-" + x);
const dirs = ["✏️editor", "👁️viewer"];
const manifests = dirs.map(d => Bun.TOML.parse(readFileSync(join(any, d, "📦️packages/🦀️rust/Cargo.toml"), "utf8")) as any);
const alias = (n: string) => n === "pack" ? "semio-framework-pack" : n;
function deps(m: any, dev: boolean): string[] { return [...new Set([...Object.keys(m.dependencies), ...(dev ? Object.keys(m["dev-dependencies"] ?? {}) : [])].map(alias))].sort(); }
const files: string[] = [];
function walk(p: string) { for (const e of readdirSync(p, {withFileTypes:true})) { const q = join(p,e.name); if(e.isDirectory() && !e.name.startsWith(".") && !["target","node_modules","🗑️generated"].includes(e.name)) walk(q); else if(e.isFile() && e.name === "Cargo.lock" && readFileSync(q,"utf8").includes('name = "semio-s-artifact-stdio-txt-tests"')) files.push(q); } }
for (const dir of ["✏️s", "🌎️hub"]) walk(dir);
if (readFileSync("Cargo.lock","utf8").includes('name = "semio-s-artifact-stdio-txt-tests"')) files.push("Cargo.lock");
const changes = files.map(file => {
 let s=readFileSync(file,"utf8"), dev=resolve(file)===resolve(base,"Cargo.lock");
 if (names.some(n=>s.includes('name = "'+n+'"'))) throw Error("already has unit: "+file);
 const block=/\[\[package\]\]\nname = "semio-s-artifact-stdio-txt-tests"[\s\S]*?(?=\n\[\[package\]\]|$)/;
 const old=s.match(block)?.[0]; if(!old) throw Error("missing aggregate: "+file);
 let fresh=old; for(const name of names) {const line=' "'+name+'",\n';const anchor=' "semio-s-artifact-stdio-txt-'+(name.endsWith("editor")?"examples":"schema")+'",\n';if(!fresh.includes(anchor))throw Error("missing anchor: "+file);fresh=fresh.replace(anchor,name.endsWith("editor")?line+anchor:anchor+line);}
 let inserts: string[]=[]; for(let i=0;i<names.length;i++){const ds=deps(manifests[i],dev); for(const d of ds) if(!s.includes('name = "'+d+'"')) throw Error("missing dependency "+d+" in "+file); inserts.push('[[package]]\nname = "'+names[i]+'"\nversion = "0.1.0"\ndependencies = [\n'+ds.map(d=>' "'+d+'",\n').join("")+']\n\n'); }
 s=s.replace(block,fresh); const anchor='[[package]]\nname = "semio-s-artifact-stdio-txt-examples"';if(!s.includes(anchor))throw Error("missing package anchor: "+file);s=s.replace(anchor,inserts[0]+anchor); const viewerAnchor='[[package]]\nname = "semio-s-artifact-stdio-txt-test-oracle"'; const after='[[package]]\nname = "semio-s-artifact-stdio-txt-tests"'; const at=s.indexOf(after); const end=s.indexOf("\n[[package]]", at+1); if(end<0) throw Error("missing viewer position: "+file); s=s.slice(0,end+1)+inserts[1]+s.slice(end+1);
 return {file, old:readFileSync(file,"utf8"), next:s, dev};
});
if(process.argv.includes("--apply")) for(const c of changes){if(readFileSync(c.file,"utf8")!==c.old)throw Error("changed concurrently: "+c.file);writeFileSync(c.file,c.next);}
console.log(JSON.stringify({files:changes.length, dev:changes.filter(x=>x.dev).map(x=>x.file), maxPathBytes:Math.max(...changes.map(x=>Buffer.byteLength(resolve(x.file)))), applied:process.argv.includes("--apply")},null,2));
