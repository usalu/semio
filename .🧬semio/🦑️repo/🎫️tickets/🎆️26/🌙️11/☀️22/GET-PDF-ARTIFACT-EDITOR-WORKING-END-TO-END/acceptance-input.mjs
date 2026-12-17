import roster from "./acceptance-input-roster-1217.json" with {type:"json"};
import {createHash} from "node:crypto";
import {constants} from "node:fs";
import {lstat, open, realpath, readdir} from "node:fs/promises";
import {isAbsolute, join, resolve} from "node:path";

const maxFiles=128,maxBytes=2097152,maxTotal=16777216,maxPath=256;
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const same=(a,b)=>a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;

/** 🔎️ Compares a finite reviewed ticket roster across two physical directories; this grants no overlay authority. */
export async function verifyAcceptanceInputsV1(source,copy,names) {
 if (![source,copy].every(path=>typeof path==="string"&&isAbsolute(path)&&resolve(path)===path&&path.length<=maxPath)||source===copy||!Array.isArray(names)||!names.length||names.length>maxFiles) throw Error("Bounded physical input roots and roster required");
 const keys=new Set();for(const name of names){if(typeof name!=="string"||!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(name)||name.endsWith(".")||name.length>128||keys.has(name.toLowerCase()))throw Error("Unique ticket input filenames required");keys.add(name.toLowerCase());}
 const roots=await Promise.all([source,copy].map(async path=>{const stat=await lstat(path,{bigint:true});if(!stat.isDirectory()||stat.isSymbolicLink()||await realpath(path)!==path)throw Error("Physical input directory required");return stat;}));
 if(same(roots[0],roots[1]))throw Error("Distinct input directories required");
 const exactInventory=async()=>{const entries=await readdir(copy);if(entries.length!==names.length||entries.some(name=>!names.includes(name)))throw Error("Exact clone input inventory required");};
 await exactInventory();
 let total=0;const rows=[],observed=[];
 const read=async(root,name)=>{const path=join(root,name);if(path.length>maxPath)throw Error("Input path too long");const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(maxBytes))throw Error("Bounded regular input required");const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));try{const opened=await file.stat({bigint:true});if(!same(before,opened))throw Error("Input changed");const bytes=await file.readFile();const after=await file.stat({bigint:true}),named=await lstat(path,{bigint:true});if(!same(before,after)||!same(before,named))throw Error("Input changed");observed.push({path,stat:before});return bytes;}finally{await file.close();}};
 for(const name of names){const a=await read(source,name),b=await read(copy,name);total+=a.length;if(total>maxTotal||!a.equals(b))throw Error("Input content differs or exceeds bound");rows.push(Object.freeze({name,bytes:a.length,sha256:hash(a)}));}
 await exactInventory();
 for(const row of observed)if(!same(row.stat,await lstat(row.path,{bigint:true})))throw Error("Input changed during verification");
 for(let i=0;i<2;i++){const root=[source,copy][i],after=await lstat(root,{bigint:true});if(!same(roots[i],after)||await realpath(root)!==root)throw Error("Input directory changed");}
 return Object.freeze(rows);
}

/** 🧾️ Compares every reviewed ticket file; the roster is not an authority receipt. */
export function verifyReviewedAcceptanceInputsV1(source,copy) {
 return verifyAcceptanceInputsV1(source,copy,roster.ticketInputs);
}
