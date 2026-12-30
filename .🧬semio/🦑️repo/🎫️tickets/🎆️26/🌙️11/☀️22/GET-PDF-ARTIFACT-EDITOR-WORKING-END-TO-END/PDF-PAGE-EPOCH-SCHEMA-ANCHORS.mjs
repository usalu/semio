// 🧭️ Detached PDF transient epoch schema stage; publisher/renderer integration required.
import {readFile,writeFile} from 'node:fs/promises';
const changes=[
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "    pub page: u32,\n    pub revision: u32,",
    "b": "    pub page: u32,\n    pub page_selection_epoch: u64,\n    pub revision: u32,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "    pub page: Option<u32>,\n    pub revision: Option<u32>,",
    "b": "    pub page: Option<u32>,\n    pub page_selection_epoch: Option<u64>,\n    pub revision: Option<u32>,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "page: u32, revision: u32,",
    "b": "page: u32, page_selection_epoch: u64, revision: u32,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "zoom_permille, page, revision, query,",
    "b": "zoom_permille, page, page_selection_epoch, revision, query,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "self.page.is_none() && self.revision.is_none()",
    "b": "self.page.is_none() && self.page_selection_epoch.is_none() && self.revision.is_none()"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "            page: self.page.map(|_| base.page),",
    "b": "            page: self.page.map(|_| base.page),\n            page_selection_epoch: self.page_selection_epoch.map(|_| base.page_selection_epoch),"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "        self.page = later.page.or(self.page);",
    "b": "        self.page = later.page.or(self.page);\n        self.page_selection_epoch = later.page_selection_epoch.or(self.page_selection_epoch);"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "        if let Some(value) = self.page { next.page = value; }",
    "b": "        if let Some(value) = self.page { next.page = value; }\n        if let Some(value) = self.page_selection_epoch { next.page_selection_epoch = value; }"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🦀️.rs",
    "a": "#[path = \"🧬️schema/🧬️mutations/🦀️.rs\"]",
    "b": "/// 🔢 Computes an ABA-safe page-selection epoch from the captured transient root.\npub fn next_page_selection_epoch(prior: &PdfViewTransient, next_page: u32) -> Option<u64> {\n    if prior.page == next_page { Some(prior.page_selection_epoch) } else { prior.page_selection_epoch.checked_add(1) }\n}\n\n#[path = \"🧬️schema/🧬️mutations/🦀️.rs\"]"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "    pub page: u32,\n    pub revision: u32,",
    "b": "    pub page: u32,\n    pub page_selection_epoch: u64,\n    pub revision: u32,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "            page: (base.page != self.page).then_some(self.page),",
    "b": "            page: (base.page != self.page).then_some(self.page),\n            page_selection_epoch: (base.page_selection_epoch != self.page_selection_epoch).then_some(self.page_selection_epoch),"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "page: base.page, revision: base.revision,",
    "b": "page: base.page, page_selection_epoch: base.page_selection_epoch, revision: base.revision,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "page: Some(value.page), revision: Some(value.revision),",
    "b": "page: Some(value.page), page_selection_epoch: Some(value.page_selection_epoch), revision: Some(value.revision),"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "page: root.page, revision: root.revision,",
    "b": "page: root.page, page_selection_epoch: root.page_selection_epoch, revision: root.revision,"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "comment_offset: Some(value.comment_offset) }, 18), patch_work: || Ok(18)",
    "b": "comment_offset: Some(value.comment_offset) }, 19), patch_work: || Ok(19)"
  },
  {
    "f": "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🦀️.rs",
    "a": "comment_offset: root.comment_offset }.into(), 19), inverse_work: || Ok(19)",
    "b": "comment_offset: root.comment_offset }.into(), 20), inverse_work: || Ok(20)"
  }
];
const updates=new Map();
for(const {f,a,b} of changes){const source=updates.get(f)??await readFile(f,'utf8');if(source.split(a).length!==2)throw Error('epoch anchor is not unique: '+f+' '+a);updates.set(f,source.replace(a,b));}
if(process.argv.includes('--apply'))for(const [f,s] of updates)await writeFile(f,s);else console.log('validated '+changes.length+' PDF epoch schema anchors');
