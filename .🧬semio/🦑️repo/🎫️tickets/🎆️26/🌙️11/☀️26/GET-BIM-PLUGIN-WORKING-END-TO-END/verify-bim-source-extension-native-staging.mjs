import {homedir} from "node:os";
import fs from 'node:fs'; import path from 'node:path'; import {createHash} from 'node:crypto';
const [trustedName, trustedDigest, suffixArgument] = Bun.argv.slice(2);
const safeStage = name => typeof name === "string" && /^[a-z0-9][a-z0-9._-]*$/i.test(name);
const safeHash = hash => typeof hash === "string" && /^[0-9a-f]{64}$/.test(hash);
if (!safeStage(trustedName) || !safeHash(trustedDigest) || !suffixArgument) {
    throw Error("Provide verified index filename, SHA-256, and JSON array of successor manifests");
}
const suffix = JSON.parse(suffixArgument);
if (!Array.isArray(suffix) || suffix.length === 0 || !suffix.every(item => Array.isArray(item) && item.length === 2 && safeStage(item[0]) && safeHash(item[1]))) {
    throw Error("Each successor must have a stage name and manifest SHA-256");
}
const g = path.join(import.meta.dir, "🗑️generated");
const rustfmt = Bun.which("rustfmt") ?? path.join(process.env.CARGO_HOME ?? path.join(homedir(), ".cargo"), "bin", process.platform === "win32" ? "rustfmt.exe" : "rustfmt");
if (!fs.existsSync(rustfmt)) throw Error("The repo toolchain needs the rustfmt component");
const hash=x=>createHash("sha256").update(x).digest("hex");
const get=(p,h)=>{const b=fs.readFileSync(p);if(hash(b)!==h)throw Error(p);return b;};
const syntaxStarted=Bun.nanoseconds();
const trusted=JSON.parse(get(path.join(g,trustedName),trustedDigest));
const base = trusted.parent;
const deltas = [...trusted.deltas, ...suffix];
if(new Set(deltas.map(([stage]) => stage)).size !== deltas.length) throw Error("A stage cannot appear twice in a source chain");
const syntaxKnown=new Set(trusted.deltas.map(([stage])=>stage));
let parsed=0,reused=0;
const baseDir=path.join(g,base[0]);
const index=JSON.parse(get(path.join(baseDir,"inventory.json"),base[1]));
const existing=new Map(index.map(row=>[row[0],row.slice(1)]));
const touched=new Set(), drift=[];
for(const [p,live,h] of index){
 get(path.join(baseDir,"objects",h),h);
 if(!fs.existsSync(p)?live!==null:live===null||hash(fs.readFileSync(p))!==live)drift.push(p);
}
for(const [name,digest] of deltas){
 const d=path.join(g,name), stage=new Set(),extra=path.join(d,"preimages.json");
 if(fs.existsSync(extra)){
  const lexical=name==="house-ifc4-private-paged-lexical-module-delta";
  const additions=JSON.parse(lexical?get(extra,"e5ab8aeda8aed5567be86e1a70460a9cef8926ee5cbdcdac30c1dd676e4811d3"):fs.readFileSync(extra));
  const wgpu=name==="bim-retained-wgpu-admission-stage";
  const expected=lexical?[["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/✏️editor/🦀️.rs","d634e0ad70f2bf213e0e81441efabd08fafa662ed188acb14dc7784196653aa6"]]:wgpu?[["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json","7de0b324ba4145602218f516558a40db9225ad9c60623b196754f14b67c1bef0"],["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts","631183600c407f9f4d0803e1f5bb927b97e9d960e69503cb3f78e2971bdf9338"],["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/🎮️cut-route.json","fa0bacc38d6f102e68c6b5626cdb54596b26094142e497b27905e9a628999f6f"]]:[["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪧️annotation-layout/📏️dimensions/🦀️.rs","07f6e80b990b4be5a9335501fb68f73d903901c68272e135bc8106853c8b4c9d"],["🧰️framework/🔨️modules/🌱️value/🗂️ordered/🔢️numeric/🧮️scratch/🦀️.rs","21569015f221ab32c284ea778fe6406017e68aaf37afe7180b5c4facefa3c61e"],["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📏️authored/🪟️sizes/🦀️.rs","2c58674fd52b2075fc0c9901afbf6fa3816f31b04f1e38baaac8796d21fed4ac"],["🧰️framework/🔨️modules/📐️geometry/➰️loops/🦀️.rs","a80c56c95fe44c51479c0500bf3b14925118e6122caca8a060a0290eecc8c3f4"],["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs","ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96"],["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml","a0d63e7dc0a6dccfdf49a72fa97f9965dbb3b2b0c82ab10c9363dc6c3a4ed6cb"]];
  if(additions.length!==(wgpu?expected.length:1))throw Error("Unexpected supplementary preimage count");
  for(const [p,pre] of additions){
   if(!expected.some(([name,digest])=>p===name&&pre===digest)||existing.has(p))throw Error("Unexpected supplementary preimage");
   if(lexical){if(!fs.existsSync(p)||hash(fs.readFileSync(p))!==pre)drift.push(p);}
   else get(p,pre);
   get(path.join(d,"objects",pre),pre);
   existing.set(p,[pre,pre]);
  }
 }
 for(const [p,live,old,next] of JSON.parse(get(path.join(d,"updates.json"),digest))){
  const prev=existing.get(p);
  if(stage.has(p)||(prev?prev[0]!==live||prev[1]!==old:live!==null||old!==null||fs.existsSync(p)))throw Error("Overlay conflict "+p);
  const bytes=get(path.join(d,"objects",next),next);
  if(syntaxKnown.has(name))++reused;
  else if (["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock","🌎️hub/Cargo.lock","✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"].includes(p)) {
   Bun.TOML.parse(bytes.toString());
   ++parsed;
  }
  else if (p.endsWith(".vectors.json")||["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/🎮️cut-route.json"].includes(p)) {
   if(p.endsWith(".json"))JSON.parse(bytes.toString());
   else new Bun.Transpiler({loader:"ts"}).transformSync(bytes.toString());
   ++parsed;
  }
  else {
   const r=Bun.spawnSync([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:bytes});
   if(r.exitCode!==0)throw Error(p+"\n"+r.stderr.toString());
   ++parsed;
  }
  stage.add(p);touched.add(p);existing.set(p,[live,next]);
 }
}
console.log(JSON.stringify({parentFiles:index.length,overlayFiles:existing.size,deltaFiles:touched.size,deltaSteps:deltas.length,drift,parsed,reused,elapsedMs:Math.round((Bun.nanoseconds()-syntaxStarted)/1e6)}));
