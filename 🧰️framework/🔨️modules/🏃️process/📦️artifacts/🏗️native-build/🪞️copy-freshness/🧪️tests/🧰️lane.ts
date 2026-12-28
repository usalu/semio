/** 🧰️ A build lane one source copy filled, written without Cargo: two copies of a one-file workspace and the dependency record of the unit compiled from the first one.
 * @see ../🟦️.ts */
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const word=(value:number)=>{const bytes=Buffer.alloc(4);bytes.writeUInt32LE(value);return bytes;},text=(value:string)=>Buffer.concat([word(Buffer.byteLength(value)),Buffer.from(value)]);
/** 📝️ The dependency record naming exactly `path`, in the layout Cargo writes. */
export const cargoDepInfoRecordV1=(path:string):Buffer=>Buffer.concat([word(1),Buffer.from([255,1]),word(1),Buffer.from([1]),text(path),Buffer.from([0]),word(0)]);

/** 🏗️ The lane: `first` filled it, `second` holds `secondSource`; `fill` records the unit again as compiled from a copy and `kept` says whether that record is still there. */
export function filledCopyLaneV1(secondSource:string){
 const home=realpathSync(mkdtempSync(join(tmpdir(),"semio-lane-"))),first=join(home,"c","first"),second=join(home,"c","second"),build=join(home,"build"),unit=join(build,"release","build","copy-library","0123456789abcdef","fingerprint");
 for(const [root,source] of [[first,"one"],[second,secondSource]] as const){
  mkdirSync(root,{recursive:true});writeFileSync(join(root,"Cargo.toml"),"[workspace]\n");writeFileSync(join(root,"Cargo.lock"),'[[package]]\nname="copy-library"\nversion="0.1.0"\n');writeFileSync(join(root,"lib.rs"),source);
 }
 const fill=(root:string)=>{mkdirSync(unit,{recursive:true});writeFileSync(join(unit,"dep-lib-copy_library"),cargoDepInfoRecordV1(join(root,"lib.rs")));};
 fill(first);
 return {home,first,second,build,fill,kept:()=>existsSync(unit),remove:()=>rmSync(home,{recursive:true,force:true})};
}
