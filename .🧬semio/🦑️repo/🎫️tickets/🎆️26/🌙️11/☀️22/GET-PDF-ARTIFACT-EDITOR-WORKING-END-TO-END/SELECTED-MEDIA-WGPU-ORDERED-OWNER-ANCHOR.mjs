// 🪪️ Stages ordered selected-only attribution runs; replaces the older whole-batch owner stage.
import {readFile,writeFile} from 'node:fs/promises';
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs";
const before="            self.as_window_actions().queue_owned_host_effects(&action.controller_id.clone(), queued, action_owner.clone());";
const after="            let mut run = Vec::new();\n            let mut selected_run = None;\n            for effect in queued {\n                let selected = matches!(effect, semio_framework::kernel::Effect::DownloadSelectedMediaExport { .. });\n                if selected_run.is_some_and(|prior| prior != selected) {\n                    let owner = if selected_run == Some(true) { Some((session.plugin_id.clone(), session.instance_id)) } else { action_owner.clone() };\n                    self.as_window_actions().queue_owned_host_effects(&action.controller_id, core::mem::take(&mut run), owner);\n                }\n                selected_run = Some(selected);\n                run.push(effect);\n            }\n            if let Some(selected) = selected_run {\n                let owner = if selected { Some((session.plugin_id.clone(), session.instance_id)) } else { action_owner.clone() };\n                self.as_window_actions().queue_owned_host_effects(&action.controller_id, run, owner);\n            }";
const source=await readFile(file,'utf8');
if(source.split(before).length!==2)throw Error('owner split anchor is not unique');
if(process.argv.includes('--apply'))await writeFile(file,source.replace(before,after));
else console.log('validated ordered owner split anchor');
