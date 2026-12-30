import { readFileSync } from "node:fs";

const checks = [
  ["owned base revision", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs", "    pub canonical_base_revision: [u8; 32],"],
  ["raster creation", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs", "            let raster = PageRaster::new(frame, frame[2].max(frame[3]) * f64::from(self.resolution) / 72.0, None, true);"],
  ["raster allocation", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs", "        let picture = Picture { width: width as usize, height: height as usize, pixels: vec![[1.0; 3]; width as usize * height as usize] };"],
  ["source digest mutation", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/✏️set-page-content/🦀️.rs", "    pub fn over(snapshot: &PdfSnapshot, index: usize, content: PdfContent) -> Self {"],
  ["page content commit example", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📝️page-text/🦀️.rs", "    changes.push(PdfMutation::SetPageContent(SetPageContent::over(snapshot, page_index, pdf_content(content))));"],
  ["one transaction", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🦀️.rs", "    pub fn commit_transaction(transaction: protocol::TransactionRef, artifact_mutations: Vec<Mutation>) -> Self {"],
  ["hidden text operator", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🖋️content-operators/🦀️.rs", "    SetTextRenderingMode { mode: u32 },"],
  ["service request", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts", "  const requestServiceOperation = useCallback(async (baseSession: ActiveSession, operation: Extract<Effect, { readonly requestServiceOperation: unknown }>[\"requestServiceOperation\"], admit: () => boolean) => {"],
];

for (const [label, path, anchor] of checks) {
  const count = readFileSync(path, "utf8").split(anchor).length - 1;
  if (count !== 1) throw Error(label + ": expected one exact anchor; found " + count);
  console.log(label + ": one exact anchor");
}
console.log("CHECK ONLY: raster-owner transfer and revision-bound commit contracts remain prerequisites; no production writes");
