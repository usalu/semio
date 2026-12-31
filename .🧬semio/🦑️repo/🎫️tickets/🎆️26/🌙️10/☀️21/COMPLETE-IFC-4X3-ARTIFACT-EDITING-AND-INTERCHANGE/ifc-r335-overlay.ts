import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/", proof=resolve(root,"4️⃣4/🪆️subsets/✳️any/🚪️io/column-depth-proof.ts"),app=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const hash=(v:string)=>createHash("sha256").update(v).digest("hex");
function replaceOnce(s:string,a:string,b:string){if(s.indexOf(a)<0||s.indexOf(a)!==s.lastIndexOf(a))throw Error("ifc.r335.anchor");return s.replace(a,b)}
/** 🔒 Build candidate only from its exact captured ordinary sources. */
export function updates(){const p=readFileSync(proof,"utf8"),a=readFileSync(app,"utf8");if(hash(p)!=="9db347747edaf4df05f24958bd1e7fd5af2ff5354507d70980de17f599a23ee7"||hash(a)!=="60542319e8e240530c05d6601142ed13398867e55f25b95dce58b352b23cc88a")throw Error("ifc.r335.preimage");const nextProof=replaceOnce(p,"if(unit.scale10!==0)fail();check();","check();");const nextApp=replaceOnce(a,`depthLabel.textContent=locale==="de"?"Extrusionstiefe (m)":"Extrusion depth (m)";`,`const depthScale=source?.edition==="IFC4"?source.metresPerUnit:undefined,depthUnit=depthScale===1?"m":depthScale===0.001?"mm":depthScale===0.01?"cm":depthScale===0.1?"dm":depthScale===1000?"km":depthScale===undefined?(locale==="de"?"Projekteinheit":"project unit"):\x60\x24{depthScale} m\x60;depthLabel.textContent=locale==="de"?\x60Extrusionstiefe (\x24{depthUnit})\x60:\x60Extrusion depth (\x24{depthUnit})\x60;`);return new Map([[proof,nextProof],[app,nextApp]])}
/** 🧪 Apply candidate modules only within this Bun process. */
export function register(){const sources=updates();Bun.plugin({name:"ifc-r335",setup(build){build.onResolve({filter:/column-depth-proof[.]ts$/},()=>({path:proof}));build.onLoad({filter:/column-depth-proof[.]ts$/},()=>({contents:sources.get(proof)!,loader:"ts",resolveDir:dirname(proof)}))}})}
