import {createHash,randomBytes} from "node:crypto";
import {lstat,readFile,open,link,unlink} from "node:fs/promises";
import {isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with {type:"json"};
import {withStaticSitePublicationLockV1,assertStaticSiteInstallationPathsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";

type Row={path:string;bytes:number;sha256:string};
const reviewedCommit="a143b3550462f0aee7ecfa9737ec3b95225342d8";
const protectedFiles=new Set(["CNAME","README.md"]);
const hash=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
const validPath=(path:string)=>!!path&&!path.includes("\\")&&!path.includes(":")&&!path.split("/").some(x=>!x||x==="."||x==="..")&&!protectedFiles.has(path.split("/")[0]!)&&path!==".semio-site.json";

/** 🔎️ Proves an explicit normalized baseline against the exact tracked roster and checkout bytes. */
export async function verifyBaselineV1(target:string,bytes:Uint8Array,pin:string,tracked:ReadonlyMap<string,string>):Promise<readonly Row[]>{
 if(!/^[a-f0-9]{64}$/.test(pin)||hash(bytes)!==pin)throw Error("Exact reviewed baseline receipt digest required");
 const value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
 if(validateJsonSchemaSubset({...schema.$defs.SiteManifestV1,$defs:schema.$defs},value).length||value.assetReleases||value.deployedRelease)throw Error("Flat canonical baseline receipt required");
 const rows=value.files as Row[],keys=new Set<string>();
 for(const row of rows){const key=row.path.normalize("NFC").toLowerCase();if(!validPath(row.path)||keys.has(key))throw Error("Distinct unprotected baseline paths required");keys.add(key)}
 if(!keys.has("index.html"))throw Error("Baseline entry required");
 const managed=[...tracked.keys()].filter(x=>!protectedFiles.has(x));
 if(managed.length!==rows.length||new Set(managed).size!==managed.length||managed.some(x=>!rows.some(r=>r.path===x)))throw Error("Exact reviewed tracked roster required");
 assertStaticSiteInstallationPathsV1(target,[...rows.map(r=>r.path),".semio-site.json"]);
 for(const row of rows){let path=target;for(const part of row.path.split("/")){path=join(path,part);const st=await lstat(path);if(st.isSymbolicLink())throw Error("Physical baseline path required")};const st=await lstat(path);if(!st.isFile()||st.nlink!==1||st.size!==row.bytes)throw Error(`Baseline bytes differ: ${row.path}`);const data=await readFile(path),blob=createHash("sha1").update(`blob ${data.length}\0`).update(data).digest("hex");if(hash(data)!==row.sha256||blob!==tracked.get(row.path))throw Error(`Baseline bytes differ from Git: ${row.path}`)}
 return rows;
}
async function git(target:string,...args:string[]):Promise<Uint8Array>{const process=Bun.spawn(["repo","tools","exec",`--cwd=${target}`,"--light","git","--",...args],{stdout:"pipe",stderr:"pipe",env:{...Bun.env,GIT_OPTIONAL_LOCKS:"0"}});const [out,err,code]=await Promise.all([new Response(process.stdout).arrayBuffer(),new Response(process.stderr).text(),process.exited]);if(code!==0)throw Error(`Git read failed: ${err}`);return new Uint8Array(out)}
async function facts(target:string,commit:string):Promise<Map<string,string>>{
 const head=new TextDecoder().decode(await git(target,"rev-parse","--verify","HEAD")).trim();if(head!==commit)throw Error("Exact reviewed Git commit required");
 if((await git(target,"status","--porcelain=v1","--untracked-files=all")).length)throw Error("Clean checkout without untracked files required");
 const raw=new TextDecoder("utf-8",{fatal:true}).decode(await git(target,"ls-tree","-r","-z","--full-tree",commit)),out=new Map<string,string>();for(const entry of raw.split("\0").filter(Boolean)){const match=/^(100644|100755) blob ([a-f0-9]{40})\t(.+)$/u.exec(entry);if(!match||out.has(match[3]!))throw Error("Plain tracked Git files required");out.set(match[3]!,match[2]!)}return out;
}
/** 🔒️ Installs only the reviewed receipt, serialized with the canonical site publisher. */
export async function bootstrapV1(target:string,baseline:string,pin:string,commit:string,apply:boolean):Promise<number>{
 if(!isAbsolute(target)||resolve(target)!==target||commit!==reviewedCommit)throw Error("Canonical checkout and full commit required");
 const bytes=await readFile(baseline);
 return withStaticSitePublicationLockV1(target,async checkout=>{
  const marker=join(checkout,".semio-site.json");if(await lstat(marker).then(()=>true,(e:any)=>e.code==="ENOENT"?false:Promise.reject(e)))throw Error("Checkout already has a site receipt");
  if(await lstat(checkout+".publishing").then(()=>true,(e:any)=>e.code==="ENOENT"?false:Promise.reject(e)))throw Error("Existing publication journal requires review");
  const rows=await verifyBaselineV1(checkout,bytes,pin,await facts(checkout,commit));
  if(apply){await verifyBaselineV1(checkout,bytes,pin,await facts(checkout,commit));const tmp=join(checkout,`.semio-bootstrap-${randomBytes(8).toString("hex")}`),file=await open(tmp,"wx",0o600);try{await file.writeFile(bytes);await file.sync();await file.close();await link(tmp,marker)}finally{await file.close().catch(()=>{});await unlink(tmp).catch(()=>{})}}
  return rows.length;
 });
}
if(import.meta.main){const [target,baseline,pin,commit,flag,...extra]=process.argv.slice(2);if(!target||!baseline||!pin||!commit||extra.length||flag!==undefined&&flag!=="--apply")throw Error("site-bootstrap <absolute checkout> <baseline receipt> <receipt sha256> <full commit> [--apply]");console.log(`${flag?"Bootstrapped":"Verified"} ${await bootstrapV1(target,baseline,pin,commit,flag==="--apply")} reviewed files`)}
