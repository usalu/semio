import assert from "node:assert/strict";
import {join, resolve} from "node:path";

const [cutArgument, report] = process.argv.slice(2);
assert(cutArgument && report, "provide the managed source root and ticket report path");
const source = resolve(cutArgument);
const repository = process.cwd();
const compilerReceipt = Bun.file(join(source, ".snapshot.json"));
const receipt = await (await compilerReceipt.exists() ? compilerReceipt : Bun.file(source + ".receipt.json")).json();
assert.equal(receipt.origin ?? receipt.liveRoot, repository, "capture must belong to this shared checkout");
const digest = String(receipt.digest).replace(/^sha256:/u, "");
assert.match(digest, /^[0-9a-f]{64}$/u);

const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base";
const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const editor = "✏️editor";
const workbook = "🧬️schema/💡️inferences/📘️workbook";
const projections = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections";
const storeChild = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child";
const paths = [
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs",
  join(storeChild, "🦀️.rs"),
  join(storeChild, "🧪️tests/🔎️borrow/🦀️.rs"),
  join(storeChild, "🧪️tests/🔎️borrow/🔣️.json"),
  join(base, "🧬️schema/🎨️style-translation/🧪️tests/theme.rs"),
  join(base, "🧬️schema/🎨️style-translation/📦️packages/🦀️rust/Cargo.toml"),
  join(projections, "🦀️.rs"),
  join(projections, "📌️scoped/🦀️.rs"),
  join(base, editor, "🔎️find/🧪️tests/🔬️unit/goto-target.json"),
  join(base, editor, "🧪️tests/🔬️unit/🦀️.rs"),
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️window-model-scope-laws/🦀️.rs",
  join(base, editor, "🔎️find/🧪️tests/🔬️unit/goto-target.schema.json"),
  join(base, editor, "🎮️commands/goto-named-wire.hex"),
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/link-preview.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/📇️hub-group/🧪️tests/🟦️.test.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/thread-preview.rs",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/threaded-comment-preview.json",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/threaded-comment-preview.schema.json",
  "🌎️hub/Cargo.toml",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📸️component-source/🏭️producer.ts",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📸️component-source/🚀️site.ts",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📸️component-source/📸️capture.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🗄️stdio.json",
  "🌎️hub/Cargo.lock",
  "✏️s/🔌️plugins/🧩️puzzle/Cargo.toml",
  "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/📦️packages/🦀️rust/Cargo.toml",
  "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs",
  "🧰️framework/🔨️modules/📡️replication/🔗️causal/transition-row-comparison.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts",
  "🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🔣️.schema.json",
  "🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json",
  "🌎️hub/🧩️compositions/📕️norm/📦️packages/🦀️rust/Cargo.toml",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️tool-run-part-2/🦀️.rs",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🦀️.rs",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🦀️.rs",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/cell-protection.rs",
  join(base, editor, "🧪️tests/🔌️mounted-store/validation-cancellation.rs"),
  join(base, editor, "🧪️tests/🔌️mounted-store/🦀️.rs"),
  join(base, "🧬️schema/🗣️vocabulary/workbook-protection.rs"),
  join(base, "📌️worksheet-pin/displayed-sheet-source.rs"),
  join(base, "🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs"),
  join(base, "🧬️schema/📘️workbook-selection/defined-name-lookup.rs"),
  join(base, "🧬️schema/📘️workbook-selection/🧪️tests/defined-name-lookup.rs"),
  join(base, "🧬️schema/📘️workbook-selection/🧪️tests/defined-name-lookup.json"),
  join(base, "🧬️schema/📘️workbook-selection/🧪️tests/defined-name-lookup.schema.json"),
  join(base, "📌️worksheet-pin/🦀️.rs"),
  join(base, "📌️worksheet-pin/🧪️tests/🦀️.rs"),
  join(base, editor, "🔎️find/🧪️tests/🔬️unit/🦀️.rs"),
  join(base, editor, "🧪️tests/🧫️fixtures/validation-list-draft.json"),
  join(base, editor, "🧪️tests/🧫️fixtures/validation-list-draft.schema.json"),
  join(base, workbook, "🦀️.rs"),
  join(base, workbook, "validation-xml-cursor-test.rs"),
  join(base, workbook, "validation-worksheet-test.rs"),
  join(base, workbook, "validation-decimal-cases.json"),
  join(base, workbook, "validation-decimal-cases.schema.json"),
  join(base, workbook, "validation-options-cases.json"),
  join(base, workbook, "validation-options-cases.schema.json"),
  join(base, workbook, "validation-comparison-cases.json"),
  join(base, workbook, "validation-comparison-cases.schema.json"),
  join(base, workbook, "validation-list-scope-cases.json"),
  join(base, workbook, "validation-list-scope-cases.schema.json"),
  join(base, workbook, "defined-name-reference.rs"),
  join(base, workbook, "defined-name-reference.schema.json"),
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🪟️windows.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json",
  join(base, "👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/chart-worksheet.rs"),
  join(base, "👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/chart-cache.rs"),
  join(base, "🧬️schema/🧬️mutations/🦀️.rs"),
  join(base, "🧬️schema/🧬️mutations/🔣️.json"),
  join(base, "🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs"),
  join(base, "🧬️schema/🧬️mutations/🎨️set-cell-format/🦀️.rs"),
  join(base, "🧬️schema/🧬️mutations/🎨️set-style-dependencies/🦀️.rs"),
  join(base, "🧬️schema/🧬️mutations/🎨️set-cell-format/🔣️.json"),
  join(base, "🧬️schema/🧬️mutations/🎨️set-style-dependencies/🔣️.json"),
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts",
  join(base, editor, "📋️clipboard/🦀️.rs"),
  join(base, editor, "🔎️find/discovery.rs"),
  join(base, editor, "🔎️find/selection.rs"),
  join(base, editor, "🔎️find/job.rs"),
  join(base, editor, "🔎️find/🧪️tests/🔬️unit/goto.json"),
  join(base, "📦️packages/🦀️rust/Cargo.toml"),
  join(base, editor, "📋️clipboard/cross-epoch.rs"),
  join(base, editor, "🎮️commands/🔎️lookup/🦀️.rs"),
  join(base, editor, "🎮️commands/🔎️lookup/discovery.rs"),
  join(base, editor, "🧪️tests/🔌️mounted-store/retained-source.rs"),
  join(base, editor, "📖️worksheet-read/🦀️.rs"),
  join(base, editor, "📖️worksheet-read/validation-options.rs"),
  join(base, editor, "📖️worksheet-read/validation-choice-wire.schema.json"),
  join(base, editor, "📖️worksheet-read/validation-choice-wire.json"),
  join(base, editor, "🧵️retained-source/🦀️.rs"),
  join(base, "🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs"),
  join(base, editor, "🧪️tests/🔌️mounted-store/validation-cas.rs"),
  join(base, editor, "🧮️reference-work/cell-owned-revision.rs"),
  join(base, editor, "🧮️reference-work/cell-owned-driver.rs"),
  join(base, editor, "🧮️workbook-formulas/owned-formula-presence.rs"),
  join(base, editor, "🦀️.rs"),
  join(base, editor, "validation-entry-work.rs"),
  join(base, editor, "🧭️edit-rules/🦀️.rs"),
  join(base, "..", "🔒️strict", editor, "🦀️.rs"),
  join(base, "..", "🌉️transitional", editor, "🦀️.rs"),
  join(base, workbook, "defined-name-list.rs"),
  join(base, workbook, "validation-worksheet.rs"),
  join(base, workbook, "validation-xml-cursor.rs"),
  join(base, workbook, "validation.rs"),
  join(base, workbook, "validation-cursor.rs"),
  join(renderer, "🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts"),
  join(renderer, "🗣️Interpreter/✍️input-views/🟦️.tsx"),
  join(renderer, "🗣️Interpreter/🎯️commit-lane/🟦️.ts"),
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🎯️focus/🟦️.ts",
];
const sha = async (directory: string, path: string) => {
  const file = Bun.file(join(directory, path));
  return await file.exists()
    ? new Bun.CryptoHasher("sha256").update(await file.arrayBuffer()).digest("hex")
    : null;
};
const rows = await Promise.all(paths.map(async path => {
  const [cut, live] = await Promise.all([sha(source, path), sha(repository, path)]);
  return {path, cut, live, status: cut && live && cut === live ? "match" : "different or absent"};
}));
const differences = rows.filter(row => row.status !== "match");
console.log(`${rows.length - differences.length}/${rows.length} inputs match source ${digest}`);
for (const row of differences) console.log(row.status, row.path, row.cut, row.live);
await Bun.write(report, [
  "# Fresh XLSX release source readback",
  "",
  `Managed source receipt SHA-256 \`${digest}\`. Each listed compiler input was compared byte-for-byte by SHA-256 against the live checkout at ${new Date().toISOString()}.`,
  "",
  ...rows.map(({path, cut, live, status})=>`- \`${path}\` — ${status}. Cut \`${cut ?? "absent"}\` and live \`${live ?? "absent"}\`.`),
  "",
  "This comparison establishes source identity for the listed inputs. Compilation, the browser matrix and Pages promotion have separate receipts.",
  "",
].join("\n"));
process.exitCode = differences.length ? 1 : 0;
