// 🪪️ Stages owner-specific selected-only deferred dequeue; requires selected effect staging.
import {readFile,writeFile} from 'node:fs/promises';
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs";
const changes=[
  [
    "    /// 🧭️ Advances one document-load boundary before releasing its dependent effects.\n    pub fn poll_deferred_document_effects",
    "    fn selected_effect_batch_is_live(&self, batch: &DeferredHostEffects) -> bool {\n        let effects = batch.effects.as_slice();\n        if effects.is_empty() || !effects.iter().all(|effect| matches!(effect, semio_framework::kernel::Effect::DownloadSelectedMediaExport { .. })) { return false; }\n        let Some((plugin, instance)) = batch.action_owner.as_ref() else { return false; };\n        let primary = self.docs.session.iter();\n        let secondary = self.docs.spawned_session.iter().filter(|_| self.plugins.space_mode);\n        let mut owners = primary.chain(secondary).filter(|session| session.plugin_id == *plugin && session.instance_id == *instance && session.app.controller_id == batch.controller_id);\n        owners.next().is_some() && owners.next().is_none()\n    }\n\n    /// 🧭️ Advances one document-load boundary before releasing its dependent effects.\n    pub fn poll_deferred_document_effects"
  ],
  [
    "            if batch.session == self.document_effect_session() {\n                self.apply_host_effects_until_load(&batch.controller_id, batch.effects, false, batch.action_owner);\n            }",
    "            let selected_only = !batch.effects.as_slice().is_empty() && batch.effects.as_slice().iter().all(|effect| matches!(effect, semio_framework::kernel::Effect::DownloadSelectedMediaExport { .. }));\n            if if selected_only { self.selected_effect_batch_is_live(&batch) } else { batch.session == self.document_effect_session() } {\n                self.apply_host_effects_until_load(&batch.controller_id, batch.effects, false, batch.action_owner);\n            }"
  ]
];
let source=await readFile(file,'utf8');
for(const [before,after] of changes){if(source.split(before).length!==2)throw Error('anchor not unique: '+before.slice(0,70));source=source.replace(before,after)}
if(process.argv.includes('--apply'))await writeFile(file,source);else console.log('validated selected deferred dequeue anchors');
