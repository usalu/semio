import {createHash} from "node:crypto";
import {lstat,readFile,readdir,realpath} from "node:fs/promises";
import {basename,dirname,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";

const args=process.argv.slice(2),keys=new Set(["--cut","--holder-pid","--overlay","--entry-url","--origin"]),values={};
try{
 for(let i=0;i<args.length;i+=2){const key=args[i],value=args[i+1];if(!keys.has(key)||!value||Object.hasOwn(values,key))throw Error("Expected unique --cut, --holder-pid and optional --overlay, --entry-url, --origin");values[key]=value;}
 const workspace=resolve(process.cwd()),cut=resolve(values["--cut"]??""),pid=values["--holder-pid"];
 if(!values["--cut"]||!/^[1-9][0-9]*$/u.test(pid??""))throw Error("Explicit cut and holder PID required");
 const owner=await import(pathToFileURL(join(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
 const base=resolve(owner.checkoutSnapshotBaseV1(workspace));
 if(dirname(cut)!==base||await realpath(cut)!==cut)throw Error("Cut is not the explicitly owned checkout generation");
 const proof=await owner.requireCheckoutSnapshotRootV1(cut,workspace),rows=await owner.readCheckoutSnapshotRowsV1(cut);
 const holders=await readdir(join(base,".holders",basename(cut))).catch(()=>[]),matches=holders.filter(name=>name===pid||name.startsWith(pid+"-"));
 if(matches.length===0)throw Error("No matching holder for the supplied cut and PID");
 try{process.kill(Number(pid),0);}catch{throw Error("Cut holder process is not alive");}
 const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
 const lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/",processRoot="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/",lock="✏️s/🔌️plugins/🎥️shooting/",entry="✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🚀️entry/🟦️.ts";
 const required=["Cargo.toml",lock+"🏭️bridge/Cargo.lock",lock+"🗿️artifacts/🎥️shooting/Cargo.lock",lib+"🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml",lib+"🏗️build/🕸️graph/🏭️native-producer/⌨️command/📦️packages/🦀️rust/Cargo.toml",lib+"🏗️build/🕸️graph/📥️load/🔁️root-rebase/🟦️.ts",lib+"🏗️build/🧾️store-receipt/🟦️.ts",lib+"🏗️build/🧾️store-receipt/🟨️.mjs",lib+"🏗️build/🧾️store-receipt/🧬️schema/🔣️.json",lib+"🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts",lib+"🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs",lib+"🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs",lib+"⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🟦️.ts",processRoot+"🔖️owned-growth/🦀️.rs",processRoot+"🔖️owned-growth/🔌️delivery/🦀️.rs","🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts","🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs",entry];
 const files=[],checked=new Set();
 const check=async p=>{if(checked.has(p))return;const expected=rows.get(p);if(!expected)throw Error("Cut receipt has no required file: "+p);const digest=hash(await readFile(join(cut,p)));if(digest!==expected)throw Error("Cut source differs from receipt: "+p);const live=await readFile(join(workspace,p)).then(hash,()=>null);files.push({path:p,sha256:digest,liveMatches:live===digest});checked.add(p);};
 for(const p of required)await check(p);
 const schedulerPath=processRoot+"🔖️scheduler/🟦️.ts",schedulerSchema=processRoot+"🔖️scheduler/🧬️schema/🔣️.json";await check(schedulerPath);await check(schedulerSchema);
 const scheduler=await import(pathToFileURL(join(cut,schedulerPath)).href),inputs=scheduler.schedulerInputsV1(join(cut,processRoot+"📦️packages/🦀️rust/Cargo.toml")).map(p=>relative(cut,p).split(sep).join("/"));
 if(inputs.length!==12||new Set(inputs).size!==12)throw Error("Cut does not declare 12 distinct scheduler inputs");for(const p of inputs)await check(p);
 const owned=await readFile(join(cut,processRoot+"🔖️owned-growth/🦀️.rs"),"utf8"),trait=await readFile(join(cut,"🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs"),"utf8"),macro=await readFile(join(cut,"🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs"),"utf8");
 const admissionPath=processRoot+"🦀️.rs",deliverySchema=processRoot+"🔖️owned-growth/🔌️delivery/🧬️schema/🔣️.json";await check(admissionPath);await check(deliverySchema);const admission=await readFile(join(cut,admissionPath),"utf8"),protocol=JSON.parse(await readFile(join(cut,deliverySchema),"utf8")).definitions.Protocol.const;
 if(!owned.includes('include_str!("🔌️delivery/🧬️schema/🔣️.json")')||!owned.includes("fn reserved_argument()")||protocol.argument!=="--semio-owned-compiler-v1"||!admission.includes("dispatch_cli(env::args_os().collect(), |process| selected_main(process, None))")||!admission.includes("if process.get(1).is_some_and(|value| value == argument) { return owned_binding_refusal() }")||!admission.includes("selected_main(env::args_os().collect(), Some(capability))")||!trait.includes("trait ListDeltaView")||(macro.match(/impl \$crate::__mutation_diff::ListDeltaView for \$delta/gu)??[]).length!==1)throw Error("Cut scheduler selector or ListDeltaView contract is incomplete");
 const present=["--overlay","--entry-url","--origin"].filter(key=>values[key]!==undefined);
 if(present.length!==0&&present.length!==3)throw Error("Overlay, observed entry URL and service origin must be supplied together");
 let overlayResult;
 if(present.length){
  const overlay=resolve(values["--overlay"]),stat=await lstat(overlay);if(!stat.isDirectory()||stat.isSymbolicLink()||await realpath(overlay)!==overlay||overlay===cut)throw Error("Exact distinct overlay directory required");
  for(const name of [".snapshot.json",".snapshot.rows"])if(hash(await readFile(join(overlay,name)))!==hash(await readFile(join(cut,name))))throw Error("Overlay receipt differs from cut: "+name);
  for(const row of files)if(hash(await readFile(join(overlay,row.path)))!==row.sha256)throw Error("Overlay source differs from cut: "+row.path);
  const served=new URL(values["--entry-url"]),origin=new URL(values["--origin"]),coordinate=x=>x.replaceAll("\\","/").replace(/^\/+/, "");
  if(served.origin!==origin.origin||!decodeURIComponent(served.pathname).startsWith("/@fs/")||coordinate(decodeURIComponent(served.pathname).slice(5))!==coordinate(join(overlay,entry)))throw Error("Observed entry URL does not match the supplied overlay and service origin");
  const catalog=["🎮️playgrounds/🟦️.ts","🧩️plugins/🟦️.ts"].map(x=>join(overlay,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated",x));
  for(const p of catalog)if(!(await lstat(p)).isFile())throw Error("Overlay catalog output missing: "+p);
  overlayResult={root:overlay,entryUrl:served.href,origin:served.origin,catalogFiles:catalog};
 }
 console.log(JSON.stringify({match:true,cut:{root:cut,digest:proof.digest,files:proof.files,bytes:proof.bytes,holderPid:Number(pid),holderRecords:matches},overlay:overlayResult??null,schedulerInputs:inputs.length,checked:files},null,2));
}catch(error){console.error(JSON.stringify({match:false,reason:String(error?.message??error)}));process.exitCode=1;}
