import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { reverseSplice, originalPlan } from './replace-linear-plan.mjs';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/';
const ops=readFileSync(base+'🧮️content-ops/🦀️.rs','utf8'), edit=readFileSync(base+'🖱️object-edits/✍️text-edits/🦀️.rs','utf8');
for(const fragment of ['let paint = showing(original, text)?;','let restore = (object.end + 1..).map_while(read).find_map(cursor_boundary).unwrap_or(false);','content.splice(object.end + 1..object.end + 1, self.restore);','PdfOp::NextLineShowTextSpaced','replacement.extend(restore);','operators.next_if(|(index, _)| *index >= object.end)'])assert.ok(ops.includes(fragment),fragment);
for(const fragment of ['objects.sort_by_key(|object| std::cmp::Reverse(object.end))','plan_page_replacements(page.content.iter())','let font = font_for_edit_measured(&mut fonts, &mut changes,','prepared.into_operators(&object, font)','apply_page_replacements(page.content.iter(), operations)?'])assert.ok(edit.includes(fragment),fragment);
const section=ops.slice(ops.indexOf('pub fn text_cursor_after('),ops.indexOf('pub fn delete_paint('));assert.ok(section.includes('PdfOp::MoveText { .. }'));assert.ok(!section.includes('PdfOp::MoveTextSetLeading'));
const cases=JSON.parse(readFileSync(new URL('./replace-linear-plan-vectors.json',import.meta.url))).cases;
for(const c of cases){const old=reverseSplice(c.ops,c.edits),next=originalPlan(c.ops,c.edits);assert.deepEqual(next,old,c.name);assert.deepEqual(old.out.map(o=>o.k),c.kinds,c.name);assert.deepEqual(old.resources,c.resources,c.name);assert.equal(old.refused,c.refused,c.name);}
console.log(cases.length+' reverse-splice/linear-plan cases passed');
