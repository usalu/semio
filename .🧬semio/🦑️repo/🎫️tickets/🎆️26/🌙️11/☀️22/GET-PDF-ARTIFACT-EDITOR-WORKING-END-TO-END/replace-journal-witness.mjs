import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
const pdf='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/';
const mutation=readFileSync(pdf+'🧬️schema/🧬️mutations/✏️set-page-content/🦀️.rs','utf8');
for(const fragment of ['pub base: String','pub result: String','pub splices: Vec<PdfContentSplice>','if held == self.result','if held != self.base || !fits(&self.splices, page.content.len())','diff::diff_splice_page_content'])assert.ok(mutation.includes(fragment),fragment);
const edit=readFileSync('🧰️framework/🔨️modules/📡️replication/🎮️mutation/✏️edit/🦀️.rs','utf8');
for(const fragment of ['pub forwards: Vec<Op>','pub inverse:','("forwards".to_string()','("inverse".to_string()'])assert.ok(edit.includes(fragment),fragment);
const replay=readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📜️report-replay/🦀️.rs','utf8');assert.ok(replay.includes('&edit.forwards[index]'));
const record=JSON.parse(JSON.stringify({forwards:[{mutation:'setPageContent',index:0,base:'base',result:'result',splices:[{at:1,remove:1,insert:['Straße X']}]}],inverse:[],verb:'replace-all'}));
function replayOne(head,op){if(head.digest===op.result)return head;if(head.digest!==op.base)throw Error('target-mismatch');let next=[],pos=0;for(const sp of op.splices){if(sp.at<pos||sp.at+sp.remove>head.ops.length)throw Error('invalid-splice');next.push(...head.ops.slice(pos,sp.at),...sp.insert);pos=sp.at+sp.remove}next.push(...head.ops.slice(pos));return {digest:op.result,ops:next};}
const base={digest:'base',ops:['BT','Straße ss','ET']},after=replayOne(base,record.forwards[0]);assert.deepEqual(after.ops,['BT','Straße X','ET']);assert.equal(replayOne(after,record.forwards[0]),after);assert.throws(()=>replayOne({digest:'foreign',ops:base.ops},record.forwards[0]),/target-mismatch/);
console.log('journal mutation anchors and symbolic resolved-splice replay passed');
