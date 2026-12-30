"""🧩 Replace the three dynamic include invocations with exact literal fixture paths."""
from pathlib import Path
from difflib import unified_diff
HERE=Path(__file__).parent
CUT=Path('/Users/ueli/.l/3f08/c/159c5b290851')
P=Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🔬️unit/🦀️.rs')
old=(CUT/P).read_text();assert Path(P).read_text()==old
macro='''macro_rules! bim_fixture {
    ($folder:literal) => {
        include_str!(concat!("../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/", $folder, "/gbxml.xml"))
    };
}

'''
assert old.count(macro)==1
new=old.replace(macro,'')
base='../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/'
for folder in ('🏠️box','🧱️stack','🏘️zoning'):
 target=(CUT/P).parent/base/folder/'gbxml.xml';assert target.resolve().is_file()
 before=f'bim_fixture!("{folder}")';assert new.count(before)==1
 new=new.replace(before,f'include_str!("{base}{folder}/gbxml.xml")')
patch=''.join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+str(P),tofile='b/'+str(P)))
(HERE/'gbxml-static-fixtures-draft.patch').write_text(patch)
print('PASS exact three literal fixtures and unchanged source scenarios')
