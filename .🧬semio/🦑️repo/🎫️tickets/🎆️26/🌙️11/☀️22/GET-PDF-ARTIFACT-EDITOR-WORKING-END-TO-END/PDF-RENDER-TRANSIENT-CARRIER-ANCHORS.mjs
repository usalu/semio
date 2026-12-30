// 🫧️ Detached committed-render transient-generation carrier; integration remains required.
import {readFile,writeFile} from 'node:fs/promises';
const changes=[
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs",
    "a": "    committed_render_snapshot: bool,",
    "b": "    committed_render_snapshot: bool,\n    render_transient_generation: Option<u64>,",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs",
    "a": "committed_render_snapshot: false,",
    "b": "committed_render_snapshot: false, render_transient_generation: None,",
    "count": 4
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs",
    "a": "    /// 🧾️ Returns the exact live store envelope id bound to this host render pass.",
    "b": "    /// 🫧️ Attaches the generation paired with the transient root borrowed for this render.\n    pub fn with_render_transient_generation(mut self, generation: u64) -> Self {\n        self.render_transient_generation = Some(generation);\n        self\n    }\n\n    /// 🪪️ Returns render-pinned document and transient stamps only for a committed mounted view.\n    pub fn committed_render_transient_owner(&self) -> Option<(AppRenderOperationContext, &'a str, u64)> {\n        let operation = self.committed_render_operation()?;\n        let parent = self.parent_document_id.filter(|id| !id.is_empty())?;\n        self.instance.as_ref()?;\n        Some((operation, parent, self.render_transient_generation?))\n    }\n\n    /// 🧾️ Returns the exact live store envelope id bound to this host render pass.",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs",
    "a": "            let transient = self.stores.transient_store.current_root();\n            let transient = TransientView { snapshot: transient.as_ref(), window: window_transient.as_ref().map(|authority| &authority.snapshot) };\n            let rendered=if A::uses_render_work(body_key){",
    "b": "            let transient = self.stores.transient_store.current_root();\n            let transient_generation = self.stores.transient_store.generation_now();\n            let doc = doc.with_render_transient_generation(transient_generation);\n            let transient = TransientView { snapshot: transient.as_ref(), window: window_transient.as_ref().map(|authority| &authority.snapshot) };\n            let rendered=if A::uses_render_work(body_key){",
    "count": 1
  }
];
const updates=new Map();
for(const {f,a,b,count} of changes){const source=updates.get(f)??await readFile(f,'utf8');if(source.split(a).length-1!==count)throw Error('transient carrier anchor count changed: '+f);updates.set(f,source.replaceAll(a,b));}
if(process.argv.includes('--apply'))for(const [f,s] of updates)await writeFile(f,s);else console.log('validated committed-render transient carrier anchors');
