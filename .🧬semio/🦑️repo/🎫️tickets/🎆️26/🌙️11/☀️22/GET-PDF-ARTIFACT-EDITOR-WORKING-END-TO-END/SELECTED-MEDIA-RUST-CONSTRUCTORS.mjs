// 🎯️ Coordinated ordinary-export constructors and SPR facade for selected-media.
import { readFile,writeFile } from 'node:fs/promises';
import { join } from 'node:path';
const root=process.cwd();
const changes=[
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🎛️handle-doors/🦀️.rs",
    "a": "expected_base_revision: revision, checkpoint_id };",
    "b": "expected_base_revision: revision, checkpoint_id, selector: None };"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/📥️driver.rs",
    "a": "expected_base_revision: owner.base_revision, checkpoint_id: None,",
    "b": "expected_base_revision: owner.base_revision, checkpoint_id: None, selector: None,"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🧪️tests/🦀️.rs",
    "a": "expected_base_revision:law[\"command\"][\"revision\"].as_str().unwrap().parse().unwrap(),checkpoint_id:None};",
    "b": "expected_base_revision:law[\"command\"][\"revision\"].as_str().unwrap().parse().unwrap(),checkpoint_id:None,selector:None};"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧪️tests/⚖️invocation-failure/🦀️.rs",
    "a": "expected_base_revision:input[\"command\"][\"revision\"].as_str().unwrap().parse().unwrap(),checkpoint_id:None});",
    "b": "expected_base_revision:input[\"command\"][\"revision\"].as_str().unwrap().parse().unwrap(),checkpoint_id:None,selector:None});"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs",
    "a": "AppCommand, AppFrame, AppEmitFrameView",
    "b": "AppCommand, MediaExportSelector, AppFrame, AppEmitFrameView"
  }
];
const updates=[];
for(const {f,a,b} of changes){const p=join(root,f),s=await readFile(p,'utf8');if(s.split(a).length!==2)throw Error('anchor is not unique: '+f);updates.push([p,s.replace(a,b)])}
if(process.argv.includes('--apply'))for(const [p,s] of updates)await writeFile(p,s);else console.log('validated '+updates.length+' anchors; no files changed');
