const fs = require('node:fs');
const path = require('node:path');
const base = '🧰️framework/🛍️products/💻️os/🔨️modules';
const cut = '/Users/ueli/.l/3f08/c/bdc1dbcff86d';
const files = {
  history: '📡️spr/📜️history/🦀️.rs',
  spr: '📡️spr/🦀️.rs',
  text: '🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs',
  textRoot: '🏪️store/🚪️io/📝️text/🦀️.rs',
  store: '🏪️store/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs',
  child: '🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🦀️.rs',
};
const input = Object.fromEntries(Object.entries(files).map(([k, p]) => [k, fs.readFileSync(path.join(base, p), 'utf8')]));
const old = Object.fromEntries(Object.entries(files).map(([k, p]) => [k, fs.readFileSync(path.join(cut, base, p), 'utf8')]));
const next = { ...input };
function section(s, start, end) {
  const a = s.indexOf(start), b = s.indexOf(end, a + start.length);
  if (a < 0 || b < 0) throw Error(`Missing section ${start}`);
  return s.slice(a, b);
}
function replace(k, before, after) {
  if (!before || next[k].split(before).length !== 2) throw Error(`Changed or ambiguous ${k}`);
  next[k] = next[k].replace(before, after);
}
const historyStart = '/// 📇️ [`encode_history`] closed by the head `seal`, when one is given that this log can cover.';
const historyEnd = 'async fn decode_history_from';
const oldHistory = section(old.history, historyStart, historyEnd);
const liveHistory = section(input.history, historyStart, historyEnd);
const marker = '    if log.edits.len() as u64 > options.limits.max_record_count {';
const normalize = s => s.slice(s.indexOf(marker)).replace('SprWriter::begin(BorrowedHistorySink(sink)', 'SprWriter::begin(Vec::<u8>::new()').replace('Ok(writer.position().await)', 'Ok(writer.into_sink().await)');
if (normalize(oldHistory) !== normalize(liveHistory)) throw Error('History record encoder diverged');
replace('history', liveHistory, oldHistory);
replace('spr', 'encode_history_sealed, frontier_delta', 'encode_history_sealed, encode_history_sealed_into, measure_history_sealed, frontier_delta');
const textStart = '/// 📇️ [`print_document_spr`] closed by the head state of exactly this envelope, when the caller has one.';
const textEnd = '/// 🎯️ Inverse of [`print_document_spr`]';
const oldText = section(old.text, textStart, textEnd);
const liveText = section(input.text, textStart, textEnd);
const startBuilder = '    validate_persisted_conflicts(envelope).await?;';
const oldBuilder = section(oldText, startBuilder, '    Ok(history_log_of(envelope, edits, 0).await)');
const liveBuilder = section(liveText, startBuilder, '    let log = history_log_of(envelope, edits, 0).await;');
if (oldBuilder !== liveBuilder) throw Error('Live history projection diverged');
replace('text', liveText, oldText);
replace('textRoot', 'print_document_spr, print_document_spr_after', 'print_document_spr, measure_document_spr, measure_document_spr_sealed, print_document_spr_after');
const storeStart = '    /// 📏️ Selects an optional head against the caller\'s exact full-archive framing before emitting the pair.';
const storeEnd = '    /// 📇️ The head state of exactly this store\'s history';
const boundedStore = section(old.store, storeStart, storeEnd);
replace('store', storeEnd, boundedStore + storeEnd);
const childStart = '    /// 📏️ Captures the same document, omitting only its optional head when exact archive framing exceeds the budget.';
const childEnd = '    /// 🧑️ Whether the document holds anybody\'s work:';
const boundedChild = section(old.child, childStart, childEnd)
  .replace('        let parent_generation = stores.store.generation_now();\n        let child_generation = self.child_content_generation;', '        let frontier = self.archive_frontier(stores);')
  .replace('stores.store.generation_now() != parent_generation || self.child_content_generation != child_generation', 'self.archive_frontier(stores) != frontier');
replace('child', '    /// 🌱️ [`Self::document_archive`]', boundedChild + '    /// 🌱️ [`Self::document_archive`]');
for (const [k, p] of Object.entries(files)) if (fs.readFileSync(path.join(base, p), 'utf8') !== input[k]) throw Error(`Concurrent change: ${k}`);
for (const [k, p] of Object.entries(files)) fs.writeFileSync(path.join(base, p), next[k]);
console.log(`Restored ${Object.keys(files).length} coherent bounded capture source slices`);
