import {test, expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';

test('transition candidate stores a scoped cursor and authenticates each row', async () => {
 const candidate = await readFile('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/transition-candidate.rs', 'utf8');
 const comparison = await readFile('🧰️framework/🔨️modules/📡️replication/🔗️causal/transition-row-comparison.rs', 'utf8');
 const scoped = comparison.slice(comparison.indexOf('pub struct ScopedTransitionRowComparison'), comparison.indexOf('#[cfg(test)]'));
 using db = new Database(':memory:');
 expect(db.query('SELECT ?1 <> ?2 AS separate').get('scoped', 'borrowed')).toEqual({separate:1});
 expect(candidate).toContain('comparison: Option<semio_os_spr::causal::ScopedTransitionRowComparison>');
 expect(candidate).not.toContain('comparison: Option<semio_os_spr::causal::RetainedTransitionRowComparison>');
 expect(candidate).toContain('compare.advance(row, established, child,');
 expect(scoped).toContain('incoming: &MutationEnvelope, established: &MutationEnvelope');
 expect(scoped).toContain('RetainedTransitionRowComparison::new(incoming, established)');
});
