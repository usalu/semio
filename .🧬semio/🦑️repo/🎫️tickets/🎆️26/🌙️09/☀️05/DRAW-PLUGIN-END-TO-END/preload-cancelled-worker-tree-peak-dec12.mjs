/** 🧪 Loads the guarded ticket candidate into the registered Bun test files. */
import { plugin } from "bun";
import { createHash } from "node:crypto";
const target = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
const before = "const learnedMegabytes=done===resolve||value?.code==='memory-budget'?entry.peakMegabytes:entry.treePeakMegabytes;try{if(learnedMegabytes&&!entry.cancelled&&value?.code!==\"plan-cut\"&&value?.code!==\"plan-grant\"&&value?.code!==\"slice-recycle\")learned.write(Math.round(learnedMegabytes*(value?.code==='memory-budget'||value?.code==='plan-grant'?(elasticity.learnedGrowthBasisPoints??10000)/10000:1))";
const after = "const learnedMegabytes=entry.cancelled?entry.treePeakMegabytes:done===resolve||value?.code==='memory-budget'?entry.peakMegabytes:entry.treePeakMegabytes;try{if(learnedMegabytes&&(entry.cancelled||value?.code!==\"plan-cut\"&&value?.code!==\"plan-grant\"&&value?.code!==\"slice-recycle\"))learned.write(Math.round(learnedMegabytes*(!entry.cancelled&&(value?.code==='memory-budget'||value?.code==='plan-grant')?(elasticity.learnedGrowthBasisPoints??10000)/10000:1))";
plugin({name:"cancelled-worker-tree-peak-candidate",setup(build){
 build.onLoad({filter:/slice-pool[\\/]🟨️\.mjs$/}, async args => {
  if (!args.path.replaceAll("\\", "/").endsWith(target)) throw new Error("unexpected slice-pool path");
  const source = await Bun.file(args.path).text();
  const hash = createHash("sha256").update(source).digest("hex");
  if(hash !== "412e25f930091817ee47626830c3846e7a3fa27994765a3fb57381ce69a71614" || source.split(before).length !== 2) throw new Error("slice-pool candidate base changed");
  process.stderr.write("candidate applied to " + args.path + "\n");
  return {contents:source.replace(before,after),loader:"js"};
 });
}});
