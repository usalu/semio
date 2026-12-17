import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { dirname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const [sourcePath, outputPath] = process.argv.slice(2);
if (!sourcePath || !outputPath) throw new Error("usage: wand-stage-overlay.ts SOURCE GENERATED_OUTPUT");
const generated = resolve(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
if (!resolve(outputPath).startsWith(generated + sep) || resolve(sourcePath) === resolve(outputPath)) throw new Error("output must be inside the ticket generated folder");
let source = await readFile(sourcePath, "utf8");
const digest = createHash("sha256").update(source).digest("hex");
if (digest !== "681a59ce214e76040a7db63bc2ae3055a7d53e0aafe68b610545c6771bcb1d71") throw new Error(`unwitnessed source: ${digest}`);
const edit = (before: string, after: string) => {
  if (source.split(before).length !== 2) throw new Error(`expected unique anchor: ${before}`);
  source = source.replace(before, after);
};
edit("#[path=\"📦️coverage/🦀️.rs\"]", "mod wand_stage_probe { include!(env!(\"SEMIO_WAND_PROBE_RS\")); }\n\n#[path=" + JSON.stringify(resolve(dirname(sourcePath), "📦️coverage/🦀️.rs")) + "]");
const step = "fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,OriginalTurnFailure>{";
edit(step, step + "\n        let _wand_probe = wand_stage_probe::Span::begin(self as *const _ as usize, self.stage as usize, self.request.as_ref().is_some_and(|request| request.method == \"wand\"));");
const close = "fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{";
edit(close, close + "\n        let mut wand_probe = wand_stage_probe::Span::begin(self as *const _ as usize, 13, false);");
const terminal = "Ok(if self.empty(){semio_framework_job::InteractiveJobCloseStep::Complete {progress}}else{semio_framework_job::InteractiveJobCloseStep::Pending {progress}})";
edit(terminal, "let empty = self.empty(); if empty { wand_probe.finish(); }\n        Ok(if empty {semio_framework_job::InteractiveJobCloseStep::Complete {progress}}else{semio_framework_job::InteractiveJobCloseStep::Pending {progress}})");
await writeFile(outputPath, source);
console.log(JSON.stringify({ sourcePath, digest, outputPath }));
