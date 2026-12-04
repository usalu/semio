import {createHash} from "node:crypto";
import {mkdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {posix,join,resolve} from "node:path";

export type TomlV1=Record<string,any>;
export type ClosureV1={readonly root:string;readonly members:readonly string[];readonly missing:readonly string[];readonly digest:string};
export type ClosedWorkspaceV1={readonly closure:ClosureV1;readonly manifest:string;readonly manifestDigest:string;readonly links:readonly {readonly link:string;readonly target:string}[]};
export type ClosedReceiptV1={readonly closureDigest:string;readonly manifestDigest:string;readonly members:readonly string[];readonly argv:readonly string[];readonly status:number|null};

const sha=(s:string)=>createHash("sha256").update(s).digest("hex");
const KINDS=["dependencies","dev-dependencies","build-dependencies"];

/** 🧱️ Dependency tables of one manifest, including every `[target.<cfg>.*]` table. See https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html */
const depTables=(m:TomlV1):TomlV1[]=>[...KINDS.map(k=>m[k]),...Object.values<TomlV1>(m.target??{}).flatMap(t=>KINDS.map(k=>t?.[k]))].filter(Boolean);

/** 🔗️ Path dependencies of `manifest` at `dir` as normalized root-relative directories; `workspace = true` resolves through the root `[workspace.dependencies]`. */
export const pathDepsV1=(dir:string,manifest:TomlV1,rootManifest:TomlV1):string[]=>{
 const shared=rootManifest.workspace?.dependencies??{},out=new Set<string>();
 for(const t of depTables(manifest))for(const [name,spec] of Object.entries<any>(t)){
  if(spec&&typeof spec==="object"&&spec.workspace===true){const p=shared[name]?.path;if(typeof p==="string")out.add(posix.normalize(p));continue;}
  if(spec&&typeof spec==="object"&&typeof spec.path==="string")out.add(posix.normalize(posix.join(dir,spec.path)));
 }
 return [...out].sort();
};

/** 🧮️ Transitive closure of one package directory over path dependencies, read only from the directories it reaches; unrelated members are never loaded. */
export const closureV1=(root:string,load:(dir:string)=>TomlV1|undefined,rootManifest:TomlV1):ClosureV1=>{
 const seen=new Set<string>(),missing=new Set<string>(),todo=[posix.normalize(root)];
 while(todo.length){
  const d=todo.pop()!;if(seen.has(d))continue;seen.add(d);
  const m=load(d);if(!m){missing.add(d);continue;}
  todo.push(...pathDepsV1(d,m,rootManifest));
 }
 const members=[...seen].filter(d=>!missing.has(d)).sort(),miss=[...missing].sort();
 return {root,members,missing:miss,digest:sha(JSON.stringify([root,members,miss]))};
};

const chunks=(text:string)=>{const out:{head:string;body:string}[]=[];let cur={head:"",body:""};for(const line of text.split("\n")){if(/^\[/.test(line)){out.push(cur);cur={head:line.replace(/\s*#.*$/,"").trim(),body:line+"\n"};}else cur.body+=line+"\n";}out.push(cur);return out;};
const inherited=(h:string)=>/^\[workspace\.(package|dependencies|lints)([.\]])/.test(h)||/^\[(profile|patch|replace)([.\]]|$)/.test(h);

/** 🧰️ Generated closed workspace: the root's inheritable tables verbatim (same relative layout keeps every path valid) plus exactly the closure as members. */
export const closedWorkspaceV1=(rootText:string,closure:ClosureV1,rootAbs:string):ClosedWorkspaceV1=>{
 const parts=chunks(rootText),pre=parts[0].body.split("\n").filter(l=>/^cargo-features\b/.test(l)).join("\n");
 const resolver=/^resolver\s*=\s*"(\d)"/m.exec(parts.find(p=>p.head==="[workspace]")?.body??"")?.[1]??"2";
 const body=parts.filter(p=>p.head&&inherited(p.head)).map(p=>p.body.trimEnd()).join("\n\n");
 const manifest=`${pre?pre+"\n\n":""}# 🧭️ generated, do not edit: closed build graph of ${closure.root}\n[workspace]\nresolver = "${resolver}"\nmembers = [${closure.members.map(m=>JSON.stringify(m)).join(", ")}]\n\n${body}\n`;
 return {closure,manifest,manifestDigest:sha(manifest),links:closure.members.map(m=>({link:m,target:join(rootAbs,m)}))};
};

/** 🪞️ Writes the generated manifest and mirrors each member by directory link (junction on Windows, no privilege needed); the root lock is seeded so versions stay pinned. */
export const materializeClosedWorkspaceV1=(w:ClosedWorkspaceV1,dir:string,rootLock?:string)=>{
 rmSync(dir,{recursive:true,force:true});mkdirSync(dir,{recursive:true});
 for(const l of w.links){const at=join(dir,l.link);mkdirSync(resolve(at,".."),{recursive:true});symlinkSync(l.target,at,"junction");}
 writeFileSync(join(dir,"Cargo.toml"),w.manifest);
 if(rootLock)writeFileSync(join(dir,"Cargo.lock"),rootLock);
 return join(dir,"Cargo.toml");
};

/** 🏃️ One invocation scoped by exact manifest and package; the receipt is issued from the very same call, so it can never describe a different graph. */
export const runClosedCargoV1=(w:ClosedWorkspaceV1,manifestPath:string,subcommand:string,pkg:string,extra:readonly string[],spawn:(argv:readonly string[])=>{status:number|null}):ClosedReceiptV1=>{
 const argv=["cargo",subcommand,"--manifest-path",manifestPath,"-p",pkg,...extra],r=spawn(argv);
 return {closureDigest:w.closure.digest,manifestDigest:w.manifestDigest,members:w.closure.members,argv,status:r.status};
};
