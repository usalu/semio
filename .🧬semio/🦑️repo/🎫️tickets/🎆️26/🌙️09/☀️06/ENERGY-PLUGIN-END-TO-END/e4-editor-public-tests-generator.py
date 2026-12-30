"""🧩️ Draft relocation of public-contract editor tests without editing live source."""
import re
from pathlib import Path
from difflib import unified_diff
HERE=Path(__file__).parent
BASE="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
unit=BASE+"🧪️tests/🔬️unit/🦀️.rs"
defs=BASE+"🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs"
author=BASE+"🧪️tests/⚖️authoring-law/🦀️.rs"
natural=BASE+"🧪️tests/🚪️natural-file-law/🦀️.rs"
files={name:Path(name).read_text() for name in [unit,defs,author,natural]};new=dict(files)
def take(text,name,async_test=False):
 marker="semio_framework_async_macros::async_test" if async_test else "test"
 pattern=rf"(?ms)^#\[{marker}\]\n(?:async )?fn {name}\(\).*?^\}}\n"
 found=list(re.finditer(pattern,text));assert len(found)==1,(name,len(found))
 item=found[0];return text[:item.start()]+text[item.end():],item.group()
for name in ["open_file_offers_epjson_and_gbxml_beside_idf","natural_epjson_and_gbxml_files_open_and_a_generic_xml_file_is_refused_whole"]:
 new[unit],removed=take(new[unit],name)
 _,already=take(new[natural],name)
 assert removed==already, f"existing integration test diverged: {name}"
new[unit],notice=take(new[unit],"the_open_file_notice_names_each_entry_with_its_reason_in_both_languages")
new[natural]+="\n"+notice.replace("crate::editor_impl::natural_file::report_notice", "semio_s_artifact_energy_model_editor::file_transfer::natural_file::report_notice")
moving=[]
for name in ["create_energy_model_editor_builds_a_definition_for_the_editor_role","editor_dialect_matches_the_artifact_coordinate","every_declared_action_is_classified_and_resolves_to_a_command"]:
 new[defs],body=take(new[defs],name,True);moving.append(body)
imports='''
use semio_plugin::{ArtifactEditor, InteractiveJobClassification};
use semio_s_artifact_energy_model_editor::create_energy_model_editor;
use semio_s_artifact_energy_model_editor_commands::ENERGY_MODEL_RETAINED_TOOL_IDS;
use semio_s_artifact_energy_model_snapshot::MODEL_DIALECT;

fn definition() -> semio_plugin::AppDefinition {
    semio_plugin::artifact_app_laws::publish_framework_schemas();
    create_energy_model_editor()
}
'''
new[author]+="\n"+imports+"\n".join(moving)
patch=''.join(''.join(unified_diff(files[path].splitlines(True),new[path].splitlines(True),fromfile='a/'+path,tofile='b/'+path)) for path in files)
(HERE/'e4-editor-public-tests.patch').write_text(patch)
print("PASS detached public-test relocation; two pre-existing tests matched exactly")
