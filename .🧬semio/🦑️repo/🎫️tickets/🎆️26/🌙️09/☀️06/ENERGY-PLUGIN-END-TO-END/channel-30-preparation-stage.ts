import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/";
const pins = [
  ["🎞️command/📥️custody/🛂️manifest/🦀️.rs", "d67a80b626a14485b6ccc36cd8395701c920de5b5e8b6f9fed32a9ddc38efaec"],
  ["🔄️exchange/🔀️plugin-exchange/🦀️.rs", "a7fc9cea2f9ff0557ab4e7d9e03a0d5abfbcbbed40a61db54432e274e4164ba2"],
] as const;
function replaceOne(source: string, before: string, after: string) {
  if (source.split(before).length !== 2) throw Error("preparation anchor drift: " + before);
  return source.replace(before, after);
}
export function buildPreparation() {
  const sources = new Map<string, { before: string; after: string }>();
  for (const [suffix, expected] of pins) {
    const path = base + suffix, before = readFileSync(path, "utf8");
    if (createHash("sha256").update(before).digest("hex") !== expected) throw Error("preparation preimage drift: " + path);
    sources.set(path, { before, after: before });
  }
  const custody = sources.get(base + pins[0][0])!;
  custody.after = replaceOne(custody.after,
    "Result<(&str,&str,u64,Option<&str>,u32,&mut Option<ArtifactMediaExportHandle>),OriginalTurnFailure>{match self.wire.original_command(){Some(protocol::AppCommand::SubmitMediaExport{port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,..})=>Ok((port,expected_parent_document_id,*expected_base_revision,checkpoint_id.as_deref(),*variant,&mut self.media_submission))",
    "Result<(&str,&str,u64,Option<&str>,u32,Option<&str>,Option<u64>,&mut Option<ArtifactMediaExportHandle>),OriginalTurnFailure>{match self.wire.original_command(){Some(protocol::AppCommand::SubmitMediaExport{port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id,window_config_generation,..})=>Ok((port,expected_parent_document_id,*expected_base_revision,checkpoint_id.as_deref(),*variant,window_id.as_deref(),*window_config_generation,&mut self.media_submission))");
  const exchange = sources.get(base + pins[1][0])!;
  exchange.after = replaceOne(exchange.after,
    "let(port,parent,revision,checkpoint,variant,receiver)=owner.media_submission_parts()?;",
    "let(port,parent,revision,checkpoint,variant,window,generation,receiver)=owner.media_submission_parts()?;");
  exchange.after = replaceOne(exchange.after,
    "plugin_submit_media_export(runtime,instance_id,port,parent,revision,checkpoint,variant,receiver,cx).await",
    "plugin_submit_media_export(runtime,instance_id,port,parent,revision,checkpoint,variant,window,generation,receiver,cx).await");
  return sources;
}
if (import.meta.main) console.log(JSON.stringify({ files: buildPreparation().size }));
