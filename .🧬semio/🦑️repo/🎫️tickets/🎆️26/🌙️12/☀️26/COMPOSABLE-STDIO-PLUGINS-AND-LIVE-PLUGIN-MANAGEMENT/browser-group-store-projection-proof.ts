import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';
const source = readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/🦀️.rs', 'utf8');
const start = source.indexOf('pub fn plan_browser_group_store_projection');
const end = source.indexOf('pub async fn refresh_extension_store', start);
assert(start >= 0 && end > start);
const code = source.slice(start, end);
for (const required of ['parse_extension_store_records', 'candidate.manifest.version != record.version', 'program.same_browser_identity(resident)', 'conflicts with a resident plugin', 'SHELL_EXTENSION_LEDGER_CAPACITY', 'register_extension_program', 'set_extension_program_enabled', 'ShellExtensionLoadStatus::Loaded', 'register_extension_host']) assert(code.includes(required), required);
const apply = code.slice(code.indexOf('pub fn apply_browser_group_store_projection'));
assert(!apply.includes('self.plugins.retain') && !apply.includes('self.plugins.push'));
assert(!apply.includes('project_extension_record('));
console.log('browser Store group projection source invariants passed');

type Item = { id: string; version: string; enabled?: boolean; loaded?: boolean; owner?: string };
function plan(candidates: Item[], records: Item[], existing: Item[], residents: Item[], capacity: number): Item[] {
  const seen = new Set<string>(); let added = 0;
  const out = candidates.map(candidate => {
    if (seen.has(candidate.id)) throw Error('duplicate'); seen.add(candidate.id);
    const record = records.find(record => record.id === candidate.id);
    if (!record || record.version !== candidate.version) throw Error('record');
    const old = existing.find(entry => entry.id === candidate.id);
    const resident = residents.find(entry => entry.id === candidate.id);
    if (resident && (!old?.loaded || old.owner !== resident.owner || old.version !== resident.version)) throw Error('conflict');
    if (!old) added++;
    return { ...record, enabled: old?.enabled ?? true, loaded: true };
  });
  if (existing.length + added > capacity) throw Error('capacity');
  return out;
}
const row = { id: 'a', version: '1' };
assert.deepEqual(plan([row], [row], [{ ...row, enabled: false, loaded: true, owner: 'retained' }], [{ ...row, owner: 'retained' }], 1), [{ ...row, enabled: false, loaded: true }]);
assert.deepEqual(plan([row], [row], [], [], 1), [{ ...row, enabled: true, loaded: true }]);
assert.throws(() => plan([row], [row], [], [row], 1), /conflict/);
assert.throws(() => plan([row], [row], [{ ...row, loaded: true, owner: 'previous' }], [{ ...row, owner: 'foreign' }], 1), /conflict/);
assert.throws(() => plan([row], [row], [], [], 0), /capacity/);
assert.throws(() => plan([row, row], [row], [], [], 2), /duplicate/);
assert.throws(() => plan([row], [{ ...row, version: '2' }], [], [], 1), /record/);
console.log('browser Store group projection cases passed');
