/** 📦️ Which registry packages of every tracked Cargo.lock are missing in the repository's offline Cargo store, split by whether the lock check calls the lock stale. Usage: bun fleet-native-lock-store.ts <lock-check.json> <lock directories.txt> */
import {readdirSync,existsSync,readFileSync} from "node:fs";
const store=".cache/b/r/m/cargo/home/registry",have=new Set<string>();
for(const index of readdirSync(`${store}/src`))for(const name of readdirSync(`${store}/src/${index}`))if(existsSync(`${store}/src/${index}/${name}/.cargo-ok`))have.add(name);
if(existsSync(`${store}/cache`))for(const index of readdirSync(`${store}/cache`))for(const name of readdirSync(`${store}/cache/${index}`))have.add(name.replace(/\.crate$/,""));
const check=JSON.parse(readFileSync(process.argv[2]!,"utf8")),stale=new Set(check.rows.map((r:any)=>r.directory));
const locks=readFileSync(process.argv[3]!,"utf8").split("\n").filter(d=>d&&!d.includes("🎫️tickets")&&existsSync(`${d}/Cargo.lock`)),per=new Map<string,string[]>(),missing=new Map<string,number>();
for(const directory of locks){
 const lock=Bun.TOML.parse(readFileSync(`${directory}/Cargo.lock`,"utf8")) as any;
 const gone=(lock.package??[]).filter((p:any)=>p.source?.startsWith("registry")).map((p:any)=>`${p.name}-${p.version}`).filter((n:string)=>!have.has(n));
 per.set(directory,gone);for(const n of gone)missing.set(n,(missing.get(n)??0)+1);
}
console.log("store",have.size,"locks",locks.length,"stale",stale.size,"stale with gaps",[...stale].filter(d=>per.get(d as string)?.length).length,"passing with gaps",locks.filter(d=>!stale.has(d)&&per.get(d)!.length).length);
console.log("missing packages",missing.size,[...missing].sort((a,b)=>b[1]-a[1]).slice(0,10));
for(const d of [".","✏️s","✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow","✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995","✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"])console.log(d,per.get(d)?.length,per.get(d)?.slice(0,6));
