const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const file = join(process.argv[2], "📝️page-text", "🦀️.rs");
const source = readFileSync(file, "utf8");
const first = source.indexOf("fn text_slots(");
const last = source.indexOf("fn words(", first);
if (first < 0 || last < 0) throw Error("The mounted operand locator is missing");
const ports = `
struct TextSlot { operation: usize, item: Option<usize>, start: usize, length: usize }
enum PdfTextString { Text { text: String }, Bytes }
enum PdfTextArrayItem { Text { text: String }, Adjust }
enum PdfOp {
    ShowText { text: PdfTextString },
    NextLineShowText { text: PdfTextString },
    NextLineShowTextSpaced { text: PdfTextString },
    ShowTextArray { items: Vec<PdfTextArrayItem> },
    NextLine, MoveText {}, MoveTextSetLeading {}, SetTextMatrix {}, Other,
}
`;
const text = value => `PdfTextString::Text { text: ${JSON.stringify(value)}.into() }`;
function encode([kind, ...values]) {
  if (kind === "show" || kind === "next") return `PdfOp::${kind === "show" ? "ShowText" : "NextLineShowText"} { text: ${text(values[0])} }`;
  if (kind === "unreadable-next") return "PdfOp::NextLineShowTextSpaced { text: PdfTextString::Bytes }";
  if (kind === "line") return "PdfOp::NextLine";
  if (kind === "matrix") return "PdfOp::SetTextMatrix {}";
  if (kind === "move") return "PdfOp::MoveText {}";
  if (kind === "array") return `PdfOp::ShowTextArray { items: vec![${values.map(value =>
    value === null ? "PdfTextArrayItem::Adjust" : `PdfTextArrayItem::Text { text: ${JSON.stringify(value)}.into() }`).join(",")}] }`;
  throw Error("Unknown neutral fixture operator");
}
const checks = JSON.parse(readFileSync(join(__dirname, "pdf-page-text-slot-cursor.json"), "utf8")).map(({ ops, slots }) => `
  let positions = text_slots(&[${ops.map(encode).join(",")}]);
  let actual = positions.iter().map(|slot| (slot.operation, slot.item, slot.start, slot.length)).collect::<Vec<_>>();
  assert_eq!(actual, [${slots.map(([operation, item, start, length]) =>
    `(${operation}, ${item === null ? "None" : `Some(${item})`}, ${start}, ${length})`).join(",")}]);
`);
const options = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
const parsed = spawnSync("rustup", [...options, "-Zparse-crate-root-only=yes", file], { encoding: "utf8" });
if (parsed.error || parsed.status !== 0) throw Error(parsed.error ?? parsed.stderr);
const input = [ports, source.slice(first, last), "#[test] fn exact_operand_boundaries() {", ...checks, "}"].join("\n");
const checked = spawnSync("rustup", [...options, "--crate-name", "pdf_page_text_slots", "--test", "-Zno-codegen", "-"], { input, encoding: "utf8" });
if (checked.error || checked.status !== 0) throw Error(checked.error ?? checked.stderr);
console.log("Pinned Rust parsed mounted page text and type-checked the exact operand locator controls");
