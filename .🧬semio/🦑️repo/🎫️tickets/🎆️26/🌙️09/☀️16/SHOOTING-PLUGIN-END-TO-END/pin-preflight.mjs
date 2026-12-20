import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";

const lane=process.argv[2];if(!lane)throw Error("Supply the issued snapshot root");
const root=resolve(lane),manifest=JSON.parse(await readFile(root+".execution.json","utf8")),hash=b=>createHash("sha256").update(b).digest("hex");
const lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/",processRoot="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/",lock="✏️s/🔌️plugins/🎥️shooting/";
const named=[
 "🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml",
 "🏗️build/🕸️graph/🏭️native-producer/⌨️command/📦️packages/🦀️rust/Cargo.toml",
 "🏗️build/🕸️graph/📥️load/🔁️root-rebase/🟦️.ts",
 "🏗️build/🕸️graph/📥️load/🟦️.ts",
 "🏗️build/🚉️land/🧾️json-reach/🟦️.ts",
 "🏗️build/🧾️store-receipt/🧬️schema/🔣️.json",
 "🏗️build/🧾️store-receipt/🟨️.mjs",
 "🏗️build/🧾️store-receipt/🟦️.ts",
 "⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🟦️.ts",
 "⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts",
 "🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts",
 "🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs",
 "🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs",
].map(x=>lib+x).concat([
 "Cargo.toml",
 lock+"🏭️bridge/Cargo.lock",
 lock+"🗿️artifacts/🎥️shooting/Cargo.lock",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts",
 "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs",
 "🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs",
]);
const from=p=>import(pathToFileURL(join(root,p)).href);
const scheduler=await from(processRoot+"🔖️scheduler/🟦️.ts");
const inputs=scheduler.schedulerInputsV1(join(root,processRoot+"📦️packages/🦀️rust/Cargo.toml")).map(p=>relative(root,p).split(sep).join("/"));
if(inputs.length!==12||new Set(inputs).size!==12)throw Error("Expected 12 distinct scheduler inputs");
const results=[];
for(const p of [...new Set([...named,...inputs])]){
 const bytes=await readFile(join(root,p)),digest=hash(bytes),live=await readFile(p).then(hash,()=>null);
 if(manifest.files[p]!==digest)throw Error("Snapshot manifest mismatch: "+p);
 results.push({path:p,sha256:digest,liveMatches:live===digest});
}
const parser=await from("🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts"),cargo=parser.runtimeParseTomlV1(await readFile(join(root,"Cargo.toml"),"utf8")),members=cargo.workspace.members;
if(new Set(members).size!==members.length)throw Error("Duplicate root Cargo workspace member");
for(const part of ["🏗️build/🔒️leases/⌨️command/📦️packages/🦀️rust","🏗️build/🛰️serve/⌨️command/📦️packages/🦀️rust"])if(members.filter(x=>x.endsWith(part)).length!==1)throw Error("Expected one member: "+part);
const owned=await readFile(join(root,processRoot+"🔖️owned-growth/🦀️.rs"),"utf8");
if((owned.match(/mod delivery\s*;/gu)??[]).length!==1||!owned.includes("🔌️delivery/🦀️.rs"))throw Error("Expected one canonical delivery module");
for(const p of [lib+"🏗️build/🚉️land/🔬️gates/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🟦️.ts",lib+"🏗️build/🕸️graph/📜️contract/🟦️.ts",lib+"🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts"])await from(p);
const authorizers=await from(lib+"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts");
if(typeof authorizers.nxAuthorizerMemoDirectoriesV1!=="function")throw Error("Missing Nx authorizer export");
const trait=await readFile(join(root,"🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs"),"utf8"),macro=await readFile(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs"),"utf8");
if(!trait.includes("trait ListDeltaView")||(macro.match(/impl \$crate::__mutation_diff::ListDeltaView for \$delta/gu)??[]).length!==1)throw Error("ListDeltaView contract incomplete or duplicated");
console.log(JSON.stringify({root,checked:results.length,schedulerInputs:inputs.length,drift:results.filter(x=>!x.liveMatches),results},null,2));
