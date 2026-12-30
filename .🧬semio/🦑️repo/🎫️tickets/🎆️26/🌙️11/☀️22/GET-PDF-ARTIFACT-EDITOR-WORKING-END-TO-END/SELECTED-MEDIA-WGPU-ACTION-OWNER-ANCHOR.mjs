// 🪪️ Stages selected action attribution from the session that actually handled it.
import {readFile,writeFile} from 'node:fs/promises';
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs";
const before="            self.as_window_actions().queue_owned_host_effects(&action.controller_id.clone(), queued, action_owner.clone());";
const after="            let selected_owner = if queued.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::DownloadSelectedMediaExport { .. })) { Some((session.plugin_id.clone(), session.instance_id)) } else { action_owner.clone() };\n            self.as_window_actions().queue_owned_host_effects(&action.controller_id.clone(), queued, selected_owner);";
const source=await readFile(file,'utf8');
if(source.split(before).length!==2)throw Error('action owner anchor is not unique');
if(process.argv.includes('--apply'))await writeFile(file,source.replace(before,after));
else console.log('selected action owner anchor validated');
