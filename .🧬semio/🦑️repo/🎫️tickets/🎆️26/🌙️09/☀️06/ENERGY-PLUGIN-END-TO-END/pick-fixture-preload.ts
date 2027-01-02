import { plugin } from "bun";
import { resolve, dirname } from "node:path";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/";
const paths=[base+"🍰️sliced-index/affine-rays.json",base+"🌲️raycast/deformed-sides.json"];
const hashes=["75d036bd367a2d6b020474fe69652e4726aaf3e101b580485fec95630321af83","daf8df2c53befde73f011e721f3106ba6baaa60d57a6eee4eaa9003c0c1a8296"];
const proc=Bun.spawn(["repo","fleet","mesh","call","g1-m10","read","--json","--input="+JSON.stringify({paths})],{stdout:"pipe",stderr:"pipe"}); const out=await new Response(proc.stdout).text(); if(await proc.exited)throw Error("peer read failed"); const rows=JSON.parse(out).result.rows; if(rows.length!==2)throw Error("fixture count"); const files=new Map(); for(let i=0;i<2;i++){const bytes=Buffer.from(rows[i].base64,"base64");if(new Bun.CryptoHasher("sha256").update(bytes).digest("hex")!==hashes[i])throw Error("fixture changed");files.set(resolve(paths[i]),bytes.toString("utf8"));}
plugin({name:"fixture-overlay",setup(b){b.onResolve({filter:/affine-rays|deformed-sides/},a=>{const p=resolve(a.resolveDir??dirname(a.importer),a.path);return files.has(p)?{path:p,namespace:"file"}:undefined});b.onLoad({filter:/(affine-rays|deformed-sides)\.json$/,namespace:"file"},a=>({contents:"export default "+files.get(a.path)+";",loader:"js"}))}});
