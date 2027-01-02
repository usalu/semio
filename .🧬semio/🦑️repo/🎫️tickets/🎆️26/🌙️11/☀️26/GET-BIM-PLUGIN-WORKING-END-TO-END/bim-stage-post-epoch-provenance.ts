import { mkdir, readFile, writeFile, access } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-worker-terminal"),out=join(generated,"bim-post-epoch-provenance-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json"));
if(sha(bytes)!=="e4f9d462fd64140c30a1645ea98c873b7257d9ac7287dd7c173fbdd19d83ba21")throw Error("base review changed");
const native=JSON.parse(await readFile(join(generated,"bim-candidate-source-1625.json"),"utf8"));
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🗃️state/post-epoch-paint.ts";
if(JSON.parse(bytes.toString()).changes.some((x:{path:string})=>x.path===path))throw Error("base path exists");
try{await access(join(native.root,path));throw Error("native path exists")}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e}
const source=await readFile(join(import.meta.dirname,"bim-post-epoch-provenance.ts"),"utf8");
new Bun.Transpiler({loader:"ts"}).transformSync(source);
const after=sha(source);await mkdir(out,{recursive:true});await writeFile(join(out,after),source);
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes:[{path,before:null,after,source:"object",stage:"host"}]},null,2)+"\n";
await writeFile(join(out,"review.json"),review);console.log(JSON.stringify({reviewSha256:sha(review),path,after}));
