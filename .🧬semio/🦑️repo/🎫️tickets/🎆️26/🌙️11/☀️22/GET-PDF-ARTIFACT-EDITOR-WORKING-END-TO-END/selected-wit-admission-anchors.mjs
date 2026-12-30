import fs from "node:fs";

const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs";
let source = fs.readFileSync(file, "utf8");

function replace(before, after) {
  if (source.split(before).length !== 2) throw Error("WIT admission anchor absent or ambiguous: " + before.slice(0, 100));
  source = source.replace(before, after);
}

const originStart = source.indexOf("    fn origin_number(value: &str)");
const originEnd = source.indexOf("    Ok(match effect {", originStart);
if (originStart === -1 || originEnd === -1) throw Error("WIT origin validation unavailable");
const origin = source.slice(originStart, originEnd);
replace(origin, "");
const timerStart = source.indexOf("            if !ARMED_TIMERS.with(");
const timerEnd = source.indexOf("            wit::Effect::SetTimer(", timerStart);
if (timerStart === -1 || timerEnd === -1) throw Error("WIT timer validation unavailable");
const timer = source.slice(timerStart, timerEnd);
replace(timer, "            admit_wit_timer(id)?;\n");

const declaration = "fn admit_selected_wit_effect(";
replace(declaration,
  "/// 🔢️ Validates an original numeric operation identity before WIT publication.\n" +
  origin.split("\n").map(line => line.slice(4)).join("\n") +
  "\n/// ⏰️ Requires the reactor timer's original owner before WIT publication.\n" +
  "fn admit_wit_timer(id: u64) -> Result<(), semio_framework::Fault> {\n" +
  timer.split("\n").map(line => line.slice(8)).join("\n") +
  "    Ok(())\n}\n\n" + declaration);

const admission = [
  "/// 🤝️ Validates fallible effect metadata before preparing a selected export turn.",
  "fn admit_wit_effects(effects: &[Effect]) -> Result<(), semio_framework::Fault> {",
  "    use semio_framework::kernel::SelectedMediaExportSelector;",
  "    for effect in effects {",
  "        match effect {",
  "            Effect::DownloadSelectedMediaExport { port, parent_document_id, selector: SelectedMediaExportSelector::Attachment { id, .. } } =>",
  "                admit_selected_wit_effect(port, parent_document_id, id)?,",
  "            Effect::LoadOperationDocument { origin, .. } => {",
  "                origin_number(&origin.operation)?;",
  "                origin_number(&origin.generation)?;",
  "            }",
  "            Effect::SetTimer { id, .. } => admit_wit_timer(*id)?,",
  "            _ => {}",
  "        }",
  "    }",
  "    Ok(())",
  "}",
  ""
].join("\n");

replace("fn kernel_turn_result_to_wit(", admission + "\nfn kernel_turn_result_to_wit(");
replace(
  "    Ok(PreparedWitTurn(wit::TurnResult {",
  "    if result.effects.iter().any(|effect| matches!(effect, Effect::DownloadSelectedMediaExport { .. })) {\n" +
  "        admit_wit_effects(&result.effects)?;\n" +
  "    }\n" +
  "    Ok(PreparedWitTurn(wit::TurnResult {",
);

if (process.argv.includes("--apply")) fs.writeFileSync(file, source);
