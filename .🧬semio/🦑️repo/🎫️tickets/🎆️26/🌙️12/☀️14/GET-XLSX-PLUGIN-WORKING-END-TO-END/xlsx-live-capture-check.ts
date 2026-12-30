import assert from "node:assert/strict";
import {isAbsolute, join, relative, resolve, sep} from "node:path";
import {checkoutSnapshotBaseV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [argument] = process.argv.slice(2);
assert(argument && /^\.t[0-9]+-[0-9a-f]+$/.test(argument), "provide the observed managed staging basename");
const checkout = checkoutSnapshotBaseV1(process.cwd());
const stage = join(checkout, argument);
const puzzle = "✏️s/🔌️plugins/🧩️puzzle";
const facade = "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs";
const retained = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs";
const support = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base";
const projections = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections";
const storeChild = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child";
const files = [
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs","fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs","fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs","fn mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs", "fn mounted_ui_refresh_panel("],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs", "E::mounted_ui_refresh_panel"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs", "fn mounted_ui_refresh_panel("],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs", "fn take_mounted_ui_refresh_panel("],
  [storeChild + "/🦀️.rs", "pub fn local_owner_ref"],
  [storeChild + "/🧪️tests/🔎️borrow/🦀️.rs", "🔣️.json"],
  [storeChild + "/🧪️tests/🔎️borrow/🔣️.json", "artifact-child-borrowed-owner-v1"],
  [projections + "/🦀️.rs", "mod scoped;"],
  [projections + "/📌️scoped/🦀️.rs", "fn admit_mounted_panel_refresh"],
  [base + "/✏️editor/🔎️find/job.rs", "GoToNamedCell"],
  [base + "/✏️editor/🔎️find/selection.rs", "pub fn navigation_target"],
  [base + "/✏️editor/🎮️commands/🦀️.rs", "13 => Self::GoToNamedCell"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/discovery.rs","let result: Result<RetainedCloneStep, ValueError>"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find/job.rs","semio_s_artifact_stdio_xlsx_worksheet_pin::windows::WINDOW_KIND_ID"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/link-preview.rs","semio_plugin::ActionId::try_v1(origin.controller, open_link::ACTION)"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📖️worksheet-read/validation-options.rs","let result: Result<RetainedCloneStep, ValueError> = (|| {"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/📇️hub-group/🧪️tests/🟦️.test.ts","SQLite independently evaluates source-bound dependency closures"],
  ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs","#[path = \"📇️hub-group/🦀️.rs\"]"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/thread-preview.rs","let mut bodies = children(node).iter()"],
  [puzzle + "/Cargo.toml", "semio-s-artifact-stdio-zip"],
  ["🌎️hub/Cargo.toml", "semio-hub-norm-din16798-editor"],
  [facade, "ScopedTransitionRowComparison"],
  [retained, "use semio_plugin_retained_work::ArtifactGenesisPublication"],
  [support, "control:CompilerAdmissionControl,onPublished?:ArtifactPublicationOptions"],
  [base + "/✏️editor/🔎️find/selection.rs", "interaction.selection.get(CELLS_DOMAIN)?"],
  [base + "/🧬️schema/💡️inferences/📘️workbook/validation.rs", "fn decimal_bound"],
] as const;
let pending = 0, mismatches = 0;
for (const [path, marker] of files) {
  const file = Bun.file(join(stage, path));
  if (!await file.exists()) { pending++; console.log("copy pending", path); continue; }
  const bytes = await file.text();
  let present = bytes.includes(marker);
  if (path === puzzle + "/Cargo.toml" && present) {
    try {
      const row = Bun.TOML.parse(bytes).workspace.dependencies[marker];
      const manifestPath = resolve(stage, puzzle, row.path, "Cargo.toml");
      const suffix = relative(stage, manifestPath);
      if (isAbsolute(suffix) || suffix === ".." || suffix.startsWith(".." + sep)) throw Error("dependency leaves the captured source");
      const manifest = Bun.file(manifestPath);
      if (!await manifest.exists()) { pending++; console.log("copy pending", row.path); continue; }
      present = Bun.TOML.parse(await manifest.text()).package.name === (row.package ?? marker);
    } catch (error) {
      console.log("unsealed TOML observation", String(error));
      present = false;
    }
  }
  if (!present) mismatches++;
  console.log(present ? "observed" : "missing marker", path, new Bun.CryptoHasher("sha256").update(bytes).digest("hex"));
}
console.log("This is an unsealed staging observation.", {pending, mismatches});
process.exitCode = mismatches ? 1 : pending ? 2 : 0;
