from pathlib import Path
import sys
root=Path(__file__).parent/'🗑️generated/action-coordinator'
a=(root/'action-after.rs').read_text()
b=(root/'action-before.rs').read_text()
n=(root/'native-after.rs').read_text()
f=(root/'fixture.rs').read_text()
helper=a[a.index('fn with_fragment<T>'):a.index('fn invalid()->ValueError')]
assert helper in f
for name in ['admit_coordinator','advance_coordinator','take_array','array_info']:
 method=a[a.index('    pub fn '+name):]
 assert 'self.native_turn(effect' in method[:1200]
assert 'pub use semio_s_artifact_stdio_xlsx_base_packet::PacketCoordinatorStep;' in n
assert a[a.index('    /// ♻️ Returns packet'):a.index('fn with_fragment<T>')].replace('with_fragment(projection, source, effect, ActionPacketStatus::Pending, |','with_fragment(projection, source, effect, |')==b[b.index('    /// ♻️ Returns packet'):b.index('fn with_fragment(')]
assert sys.argv[1]=='source-bound projection receipt: success, denied child and failure passed'
print('native coordinator wiring and close preservation passed')
