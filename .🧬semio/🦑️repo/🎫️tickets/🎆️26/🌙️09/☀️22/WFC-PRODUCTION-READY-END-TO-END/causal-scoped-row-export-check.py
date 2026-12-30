from pathlib import Path
causal=Path("🧰️framework/🔨️modules/📡️replication/🔗️causal/📦️packages/🦀️rust/🦀️.rs").read_text()
facade=Path("🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs").read_text()
spr=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs").read_text()
caller=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/transition-candidate.rs").read_text()
owner=Path("🧰️framework/🔨️modules/📡️replication/🔗️causal/transition-row-comparison.rs").read_text()
assert 'pub struct ScopedTransitionRowComparison' in owner and 'incoming: &MutationEnvelope, established: &MutationEnvelope' in owner
assert 'pub use transition_row_comparison::{RetainedTransitionRowComparison, ScopedTransitionRowComparison};' in causal
body=facade.split('pub mod causal {',1)[1]
line=next(x for x in body.splitlines() if 'pub use semio_framework_replication_causal::{' in x and 'RetainedTransitionRowComparison' in x)
assert 'ScopedTransitionRowComparison' in line, 'causal facade must export the same scoped row comparator'
assert 'pub use protocol::causal;' in spr
assert 'semio_os_spr::causal::ScopedTransitionRowComparison::new()' in caller and 'compare.advance(row, established, child,' in caller
print('actual borrowed scoped comparator is exposed to its replay caller')
