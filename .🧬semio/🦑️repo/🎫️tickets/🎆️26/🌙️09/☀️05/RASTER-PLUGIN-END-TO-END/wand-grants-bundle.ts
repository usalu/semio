import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";

const base="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️select-pixels";
const paths={selection:base+"/🦀️.rs",coverage:base+"/📦️coverage/🦀️.rs",metrics:base+"/⏱️metrics/🦀️.rs"};
const hashes=["30ace7f8f5ed4773f933f258db72511777a749ca10ccfb80bc719a6b2a5d0d42","8d1836bc5ddd13a244e0d5ade1a72143f2b7573c3e67732f3abeee207952b4af","1cc785774079838debddd9e64b3228b3c7b04d5f37dcc7f1b0c1d5e7681945ca"];
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("anchor: "+a);return s.replace(a,b)}
export async function build(){
 let [selection,coverage,baselineMetrics]=await Promise.all([readFile(paths.selection,"utf8"),readFile(paths.coverage,"utf8"),readFile(paths.metrics,"utf8")]);
 for(const [text,index] of [[selection,0],[coverage,1],[baselineMetrics,2]] as const){const hash=createHash("sha256").update(text).digest("hex");if(hash!==hashes[index])throw Error("source hash mismatch: "+hash)}
 selection=replace(selection,"writer.advance(coverage,effect,&mut||","writer.advance(coverage,effect,&mut self.wand_metrics,&mut||");
 coverage=replace(coverage,"effect:&mut RetainedAllocationEffect<'_>,continue_work:","effect:&mut RetainedAllocationEffect<'_>,metrics:&mut super::wand_metrics::Metrics,continue_work:");
 coverage=replace(coverage,"let maximum=(effect.remaining_work_units()? as usize).min(grant.maximum_copy_bytes/32).min(1024);","let available_work=effect.remaining_work_units()? as usize;\n        if metrics.armed { metrics.scan(grant.maximum_copy_bytes,available_work); }\n        let maximum=available_work.min(grant.maximum_copy_bytes/32).min(1024);");
 selection=replace(selection,"request.method == \"wand\"), clock);","request.method == \"wand\"), clock, cx.operation().0);");
 selection=replace(selection,"self.wand_metrics.start(13, false, clock)","self.wand_metrics.start(13, false, clock, cx.operation().0)");
 const metrics=await readFile(join(import.meta.dir,"wand-grants-metrics.rs"),"utf8");return {selection,coverage,metrics,paths};
}
