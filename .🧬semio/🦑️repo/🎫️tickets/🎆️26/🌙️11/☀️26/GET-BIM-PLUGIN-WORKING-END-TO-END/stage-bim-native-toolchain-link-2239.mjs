import {readFileSync as r,writeFileSync as w,mkdirSync as mk} from "node:fs";
const t=import.meta.dir,g=t+"/🗑️generated/",d=g+"native-image-budget-live-2239";
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const old=r(g+"native-image-budget-live-2146/updates.json");if(sha(old)!=="dad3c1f1d0bc5e147d7345dafef83bfeea3db1b937e6d1512bba1465b8625d23")throw Error("old toolchain proof");
const paths=JSON.parse(old).map(([p])=>p);
const current=["e36ab9f8787dad357cb3a4d76968f6604ce8e5d1e525ba1b200754b1b079e55e","bfd519717155152dece2bd8a8ffd37f2802688753e277dc6277758396fc30a44","562f51485e8f7860f621c48e319f970e672f14ea111d344cd17031cd189e078a"];
const native="🧰️framework/🔨️modules/🏃️process/";
const utility=native+"📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts",reader=native+"🆓️free-space/📖️statfs-reader/🟨️.mjs";
const inputs=paths.map((p,i)=>{const bytes=r(p);if(sha(bytes)!==current[i])throw Error("fresh toolchain moved "+p);return[p,bytes,bytes];});
const source=r(utility,"utf8"),anchor='export const nativeImageHdiutilProgramV1="/usr/bin/hdiutil";';
if(source.indexOf(anchor)<0||source.indexOf(anchor)!==source.lastIndexOf(anchor)||source.includes("function nativeImageProgramV1"))throw Error("disk image program declaration changed");
const nativeTwin=r(utility.replace("🛠️hdiutil/🟦️.ts","🔗️attach/🦀️.rs"),"utf8");
if(!nativeTwin.includes('"disk-image-utility" => "/usr/bin/hdiutil"'))throw Error("Rust program contract changed");
const fixed=source.replace(anchor,anchor+`\n\n/** 📌️ Resolves the authored disk image program identifier to its fixed system executable. */
export function nativeImageProgramV1(id: string): string {
 if(id!=="disk-image-utility")throw new Error("Unknown disk image program id "+id);
 return nativeImageHdiutilProgramV1;
}`);
const read=r(reader);if(!read.toString().includes("function readStatfsSyncV1("))throw Error("statfs owner absent");
inputs.push([utility,Buffer.from(source),Buffer.from(fixed)],[reader,read,read]);
mk(d);mk(d+"/objects");const rows=inputs.map(([p,b,a])=>{const pre=sha(b),post=sha(a);if(sha(r(p))!==pre)throw Error("source moved "+p);w(d+"/objects/"+post,a,{flag:"wx"});return [p,pre,pre,post];});
const index=JSON.stringify(rows)+"\n",manifest=sha(index);w(d+"/updates.json",index,{flag:"wx"});
const original=r(t+"/verify-bim-live-native-image-budget-link-2148.ts","utf8");
const check=original.replace("native-image-budget-live-2146","native-image-budget-live-2239")
 .replace("dad3c1f1d0bc5e147d7345dafef83bfeea3db1b937e6d1512bba1465b8625d23",manifest)
 .replace('if (paths.size !== 3) throw Error("Image budget link requires the two shard modules and the exact platform statfs module");','if (paths.size !== 5) throw Error("Image budget link requires the exact shard, statfs, and image program inputs");')
 .replace("const stat = platform.nativeStatfsSyncV1(process.cwd());",`const programPath = [...paths.keys()].find(path => path.endsWith("🛠️hdiutil/🟦️.ts"));
if (!programPath) throw Error("Disk image program module is unavailable");
const image = await import(pathToFileURL(programPath).href);
if(image.nativeImageProgramV1("disk-image-utility")!=="/usr/bin/hdiutil")throw Error("Wrong disk image program");
let refused=false;
try { image.nativeImageProgramV1("other"); } catch { refused=true; }
if(!refused)throw Error("Unknown disk image program accepted");
const stat = platform.nativeStatfsSyncV1(process.cwd());`);
w(t+"/verify-bim-live-native-image-budget-link-2239.ts",check,{flag:"wx"});
const runner=r(t+"/run-bim-with-live-budget-overlay-2148.ts","utf8");
w(t+"/run-bim-with-live-budget-overlay-2239.ts",runner.replace("./verify-bim-live-native-image-budget-link-2148.ts","./verify-bim-live-native-image-budget-link-2239.ts"),{flag:"wx"});
console.log(JSON.stringify({manifest,rows:rows.map(([p,pre,,post])=>[p,pre,post])}));
