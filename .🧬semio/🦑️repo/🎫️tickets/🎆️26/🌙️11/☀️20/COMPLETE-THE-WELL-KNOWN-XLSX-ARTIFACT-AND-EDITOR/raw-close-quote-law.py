from pathlib import Path
import sys
p=Path(__file__).parent/'🗑️generated/raw-close-quote'
r=(p/'raw-after.rs').read_text()
f=(p/'fixture.rs').read_text()
assert 'if owner.phase!=Phase::Closing{return Ok(fixed(size_of::<Phase>()))}' in r
assert 'if owner.driver.is_some(){let field=ClipboardFieldReader::select_demand()' in r
assert 'minimum_items:2,selection_work' in r
assert 'if owner.octets.is_some(){return Ok(fixed(size_of::<Option<ClipboardOctetReader>>()))}' in r
assert 'if owner.fields.is_some(){return Ok(fixed(size_of::<Option<ClipboardFieldReader>>()))}' in r
assert sys.argv[1]=='fixed close phases and unresolved driver quote distinguished'
print('raw close phase quote source law passed')
