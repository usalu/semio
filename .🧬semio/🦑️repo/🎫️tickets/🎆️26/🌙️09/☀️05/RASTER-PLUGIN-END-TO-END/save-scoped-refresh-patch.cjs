const fs = require('node:fs');
const root = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/';
const files = {
  editor: root + '📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs',
  app: root + '📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs',
  wrapper: root + '📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs',
  projection: root + '🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs',
  helper: root + '🧵️instance/🖼️render/📥️staging/🪟️projections/📌️scoped/🦀️.rs',
  fixture: root + '🧵️instance/🖼️render/📥️staging/🪟️projections/🧪️tests/📌️scoped.csv',
  surface: root + '🧪️tests/🧬️mutation-fixtures-surface/🦀️.rs',
  implementation: root + '🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs',
};
const read = (key) => fs.readFileSync(files[key], 'utf8');
const between = (text, start, end) => {
  const first = text.indexOf(start), last = text.indexOf(end, first + start.length);
  if (first < 0 || last < 0) throw Error(`Missing unique patch boundaries: ${start}`);
  return text.slice(first, last);
};
const inserted = (text) => text.replace(/\n$/, '').split('\n').map((line) => `+${line}`).join('\n') + '\n';
let patch = '*** Begin Patch\n';
const update = (key, context, addition) => { patch += `*** Update File: ${files[key]}\n@@\n ${context}\n${inserted(addition)}`; };
for (const key of ['editor', 'app']) {
  const text = read(key);
  update(key, '    fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }', between(text, '\n    /// 📌️ The panel body', '\n    /// 📏️ Quotes a pending preparation'));
}
const wrapper = read('wrapper');
update('wrapper', '    fn take_mounted_ui_refresh(instance_id: u32) -> bool { E::take_mounted_ui_refresh(instance_id) }', between(wrapper, '    fn mounted_ui_refresh_panel(', '    fn mounted_job_preparation_retry_demand('));
const projection = read('projection');
patch += `*** Update File: ${files.projection}\n@@\n use crate::render_bundle::RenderCtx;\n${inserted(between(projection, '\n#[path = "📌️scoped/🦀️.rs"]', '\nfn admit_mounted_refresh('))}`;
patch += `@@\n mod mounted_refresh_tests {\n     use super::*;\n${inserted(between(projection, '\n    #[test]\n    fn scoped_mounted_refresh_matches_the_shared_cases()', '\n    #[test]\n    fn a_full_outbox_keeps_the_refresh_until_it_can_be_admitted()'))}`;
patch += `@@\n         if !admit_mounted_refresh(refresh_pending, &mut self.tools.typed_ui_outbox, || { A::take_mounted_ui_refresh(render_operation.app_instance_id); }) || refresh_pending { return Ok(None); }\n${inserted(between(projection, '        let owner = &self.tools.instance_operation_owner;\n        let panel = A::mounted_ui_refresh_panel', '        if !ready && preparation.progress'))}`;
for (const key of ['helper', 'fixture']) patch += `*** Add File: ${files[key]}\n${inserted(read(key))}`;
const surface = read('surface');
patch += `*** Update File: ${files.surface}\n@@\n thread_local! { static SURFACE_MOUNTED_REFRESH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }\n${inserted(between(surface, 'thread_local! { static SURFACE_MOUNTED_PANEL:', 'include!("🪟️editor-and-viewer-fixtures/🦀️.rs");'))}`;
const marker = '/// 📌️ A mounted editor\'s panel debt travels through the instance poll and the host UI outbox once.';
patch += `@@\n     assert_eq!(demand.depth, 1);\n }\n${inserted(surface.slice(surface.indexOf(marker)))}`;
const implementation = read('implementation');
const context = '    fn take_mounted_ui_refresh(instance: u32) -> bool { instance == 314159 && SURFACE_MOUNTED_REFRESH.with(|pending| pending.replace(false)) }';
update('implementation', context, between(implementation, '    fn mounted_ui_refresh_panel(', '    fn mounted_job_preparation_retry_demand('));
patch += '*** End Patch\n';
fs.writeFileSync('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/scoped-refresh-only.patch', patch);
console.log(`Saved ${Buffer.byteLength(patch)} bytes of hook-only patch.`);
