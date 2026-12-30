"""🧩 Move the existing gbXML tests to a public integration target with literal fixtures."""
from pathlib import Path
from difflib import unified_diff
HERE=Path(__file__).parent;CUT=Path('/Users/ueli/.l/3f08/c/159c5b290851')
BASE=Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import')
G=BASE/'🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml';lib=G/'🦀️.rs';test=G/'🧪️tests/🔬️unit/🦀️.rs';manifest=BASE/'📦️packages/🦀️rust/Cargo.toml'
def diff(old,new,path):return ''.join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path)))
old=(CUT/lib).read_text();block='\n#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n';assert old.count(block)==1
patch=diff(old,old.replace(block,'\n'),lib)
old=(CUT/test).read_text();macro='''macro_rules! bim_fixture {
    ($folder:literal) => {
        include_str!(concat!("../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/", $folder, "/gbxml.xml"))
    };
}

''';assert old.count(macro)==1
new=old.replace(macro,'')
base='../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/'
for folder in ('🏠️box','🧱️stack','🏘️zoning'):
 target=(CUT/test).parent/base/folder/'gbxml.xml';assert target.resolve().is_file()
 before=f'bim_fixture!("{folder}")';assert new.count(before)==1
 new=new.replace(before,f'include_str!("{base}{folder}/gbxml.xml")')
imports='''use semio_s_artifact_energy_model_import::gbxml::{decode_model, deserialize_bytes};
use semio_s_plugin_energy_engine_model::{Model, OutsideBoundary};
use semio_s_plugin_energy_engine_air_exchange::InfiltrationMethod;
use semio_framework_diagnostic::notice::Notice;
use semio_s_artifact_energy_model_export as export;
#[path = "../../📐️geometry/🦀️.rs"]
mod shell;
use shell::{area, dot, newell};
'''
assert new.startswith('use super::*;\n');new=imports+new[len('use super::*;\n'):];new=new.replace('crate::export::','export::')
patch+=diff(old,new,test)
old=(CUT/manifest).read_text()+'''\n[[test]]\nname = "central-air-import"\npath = "../../🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🌬️air/🧪️integration/🦀️.rs"\n'''
new=old+'''\n[[test]]\nname = "gbxml-import"\npath = "../../🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🔬️unit/🦀️.rs"\n'''
patch+=diff(old,new,manifest)
(HERE/'gbxml-test-isolation-draft.patch').write_text(patch)
print('PASS gbXML test scenarios preserved under detached integration owner')
