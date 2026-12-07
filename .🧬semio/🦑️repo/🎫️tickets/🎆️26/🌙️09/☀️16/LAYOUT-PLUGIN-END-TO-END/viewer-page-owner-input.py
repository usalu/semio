from pathlib import Path

root = Path(__file__).resolve().parents[7]
source = root / '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖌️render/🪟️window-config/🦀️.rs'
text = source.read_text()
start = text.index('        impl store::ConfigRecord for $config {}')
end = text.index('\n    };\n}', start)
body = text[start:end]
field_line = 'store::sparse_record_diff! { record: $config, diff: $diff, fields: { $($field: $ty),+ } }'
if body.count(field_line) != 1:
    raise SystemExit('window-config authority changed: inspect current source before regenerating')
body = body.replace(field_line, 'store::sparse_record_diff! { record: $config, diff: $diff, fields: { active_page_id: String } }')
values = {'$config':'ViewerPageConfig','$diff':'ViewerPageConfigDiff','$mutation':'ViewerPageMutation','$owner':'ViewerPageOwner','$window':'super::WINDOW_KIND_ID','$schema':'"layout.viewer-page-window.config"','$path':'"✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🎚️config"','$display':'"Set Layout Viewer Page"','$bytes':'4096'}
for before, after in values.items():
    body = body.replace(before, after)
body = body.replace('BIM window configuration', 'Layout viewer window configuration').replace('bim-window-', 'layout-viewer-window-')
if '$' in body:
    raise SystemExit('unexpanded authority token')
header = '''//! 🎚️ Persisted page selection of one addressed Layout viewer Preview window.
use semio_os_kernel as pack;
use semio_os_kernel as protocol;
use semio_os_kernel as store;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.layout.layout.viewer-page-window.config", extension = "layoutviewerpagecfg")]
pub struct ViewerPageConfig { pub active_page_id: String }

'''
print(header + body)
