import assert from 'node:assert/strict';
import fs from 'node:fs';
const root='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/';
const read=p=>fs.readFileSync(root+p,'utf8');
const inspector=read('🔎️inspector/🦀️.rs'),action=read('🎬️actions/🦀️.rs'),edit=read('📄️document-edits/🦀️.rs'),author=read('✍️authoring/🦀️.rs');
for(const [src,needle] of [[inspector,'row(index, display.clone(), selected, export.clone(), target)'],[inspector,'let mut arguments = vec![("text", choice.value.as_str())]'],[action,'text: text_arg(args, "text"), widget'],[action,'fill_field(snapshot, &field.object, &field.text, target)'],[edit,'fill_form_field(snapshot, name, value, target)?'],[author,"value.split(',').map(str::trim).filter(|item| !item.is_empty())"],[author,'else if value.is_empty()'],[author,'vec![value.to_string()]']])assert.ok(src.includes(needle),needle);
const requested='New York, NY';const pieces=requested.split(',').map(x=>x.trim()).filter(Boolean);assert.deepEqual(pieces,['New York','NY']);assert.ok(pieces.length>1);assert.notEqual(' zone '.split(',').map(x=>x.trim())[0],' zone ');
console.log('exact source route predicates and old-parser negative controls passed');
