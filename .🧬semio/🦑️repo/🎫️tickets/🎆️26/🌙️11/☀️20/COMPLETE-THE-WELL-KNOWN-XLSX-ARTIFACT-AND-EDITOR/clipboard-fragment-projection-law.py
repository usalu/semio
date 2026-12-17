import json
import sys
from pathlib import Path

root=Path(__file__).parent
source=(root/'🗑️generated/fragment-projection/fragment.rs').read_text()
fixture=(root/'🗑️generated/fragment-projection/fixture.rs').read_text()
assert 'fn fragment_key(bytes:&[u8])->bool{bytes.len()==KEY.len()&&bytes==KEY}' in source
assert 'fn fragment_key(bytes:&[u8])->bool{bytes.len()==KEY.len()&&bytes==KEY}' in fixture
assert 'source.project_paid(index,2,work,effect.grant()' in source
assert 'source.reference_identity()!=self.source' in source
assert 'turn.issuer())!=Some(self.issuer)' in source
cases=[[],['fragment'],['fragmenT','fragment','fragment'],['long-name','fragmentx'],['fragment' if i==70 else 'other' for i in range(130)]]
expected=[next((i for i,k in enumerate(keys) if k=='fragment'),None) for keys in cases]
actual=json.loads(sys.argv[1])
assert actual==expected,(actual,expected)
print(json.dumps({'cases':len(cases),'ordinals':actual}))
