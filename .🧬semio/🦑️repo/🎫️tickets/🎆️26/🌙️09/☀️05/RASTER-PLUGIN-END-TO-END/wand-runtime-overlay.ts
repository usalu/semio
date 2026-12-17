import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { dirname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const [sourcePath, outputPath] = process.argv.slice(2);
if (!sourcePath || !outputPath) throw new Error("usage: wand-runtime-overlay.ts SOURCE GENERATED_OUTPUT");
const generated = resolve(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
if (!resolve(outputPath).startsWith(generated + sep) || resolve(sourcePath) === resolve(outputPath)) throw new Error("output must be inside ticket generated folder");
let source = await readFile(sourcePath, "utf8");
const digest = createHash("sha256").update(source).digest("hex");
if (digest !== "681a59ce214e76040a7db63bc2ae3055a7d53e0aafe68b610545c6771bcb1d71") throw new Error(`unwitnessed source: ${digest}`);
const edit = (old: string, replacement: string) => { if (source.split(old).length !== 2) throw new Error(`anchor: ${old}`); source = source.replace(old, replacement); };
edit('#[path="📦️coverage/🦀️.rs"]', 'mod wand_metrics { include!(env!("SEMIO_WAND_METRICS_RS")); }\n\n#[path=' + JSON.stringify(resolve(dirname(sourcePath), "📦️coverage/🦀️.rs")) + "]");
edit("pub struct SelectPixelsWork {", "pub struct SelectPixelsWork {\n    wand_metrics: wand_metrics::Metrics,");
const wrap = (signature: string, next: string, prefix: string, suffix: string) => {
 const start = source.indexOf(signature); const end = source.indexOf(next, start);
 if (start < 0 || end < 0 || source.indexOf(signature,start+1) >= 0) throw new Error("method anchor");
 const bodyStart = start + signature.length; const tail = source.slice(bodyStart,end);
 const close = tail.lastIndexOf("    }"); if (close < 0 || tail.slice(close+5).trim()) throw new Error("method boundary");
 source = source.slice(0,bodyStart) + prefix + tail.slice(0,close).split("\n").map(line => line ? "    " + line : line).join("\n") + suffix + "\n    }\n" + source.slice(end);
};
const step = "fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,OriginalTurnFailure>{";
wrap(step, "    fn begin_close", "\n        let clock = cx.clock_source();\n        let probe = self.wand_metrics.start(self.stage as usize, self.request.as_ref().is_some_and(|request| request.method == \"wand\"), clock);\n        let result = (|| {", "\n        })();\n        let outcome = match &result { Ok(ArtifactCommandWorkStep::Complete(_)) => Some(\"completed\"), Err(_) if cx.is_cancelled() => Some(\"cancelled\"), Err(_) => Some(\"failed\"), _ => None };\n        self.wand_metrics.finish(probe, clock, outcome, false);\n        result");
const close = "fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{";
wrap(close, "    fn next_close_copy_byte_demand", "\n        let clock = cx.clock_source();\n        let probe = self.wand_metrics.start(13, false, clock);\n        let result = (|| {", "\n        })();\n        let outcome = if result.is_err() { Some(\"close-failed\") } else { None };\n        self.wand_metrics.finish(probe, clock, outcome, self.empty());\n        result");
await writeFile(outputPath, source);
console.log(JSON.stringify({sourcePath, digest, outputPath}));
