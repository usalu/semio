import os,re,shutil,json,sys
S=sys.argv[1]; T=S+'/tree/'
X='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/'
A=X+'🏅️standards/🔖️utf-8/🪆️subsets/✳️any/'
O=A+'🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/'
R=A+'🏃️runtime/📦️packages/🦀️rust/'
C=A+'📜️contract/'
E=A+'✏️editor/📦️packages/🦀️rust/'
def rd(p): return open(T+p).read()
def wr(p,s):
    os.makedirs(os.path.dirname(T+p),exist_ok=True); open(T+p,'w').write(s)
FW='../'*12
def fw(rel): return '{ path = "'+FW+rel+'/📦️packages/🦀️rust" }'
# runtime Cargo.toml
s=rd(O+'Cargo.toml')
s=s.replace('../'*14,FW).replace('workspace = "../../../../../../../../.."','workspace = "../../../../../../.."')
s=s.replace('semio-s-artifact-stdio-txt-tests','semio-s-artifact-stdio-txt-runtime').replace('Component crate of semio-s-artifact-stdio-txt: tests','Component crate of semio-s-artifact-stdio-txt: runtime')
for a,b in [('path = "../../../../../📚️examples','path = "../../../📚️examples'),('path = "../../../../💡️inferences','path = "../../../🧬️schema/💡️inferences'),('path = "../../../../🧬️mutations','path = "../../../🧬️schema/🧬️mutations'),('path = "../../../../📦️packages','path = "../../../🧬️schema/📦️packages'),('path = "../../../../../../../../../🔮️oracles','path = "../../../../../../../🔮️oracles')]:
    assert a in s,a; s=s.replace(a,b)
for k in ['semio-framework-dsl-record','semio-framework-dsl-record-derive','semio-framework-action-bus','semio-framework-schema','semio-framework-schema-composition','semio-framework-schema-state','semio-framework-value-derive','semio-s-artifact-stdio-binary','semio-s-artifact-stdio-txt-examples','semio-framework-trace','semio-ui-scene','semio-s-artifact-stdio-txt-test-oracle']: s=re.sub('(?m)^'+k+' = .*\n','',s)
s=s.replace('semio-s-artifact-stdio-txt-schema =','semio-s-artifact-stdio-txt-contract = { path = "../../../📜️contract/📦️packages/🦀️rust" }\nsemio-s-artifact-stdio-txt-editor = { path = "../../../✏️editor/📦️packages/🦀️rust" }\nsemio-s-artifact-stdio-txt-schema =',1)
wr(R+'Cargo.toml',s)
# runtime lib
s=rd(O+'🦀️.rs')
s=s.replace(s.split('\n')[0],"//! 🏃️ Runtime assembly of `semio-s-artifact-stdio-txt` — the `TxtApps` closed enum, declaration, codec, IO registry, standard, subset and viewer above the editor and contract crates.",1)
s=s.replace("semio_s_artifact_stdio_txt_schema::{STDIO_TXT_DOCUMENT_SCHEMA}","semio_s_artifact_stdio_txt_contract::{STDIO_TXT_DOCUMENT_SCHEMA}")
s=s.replace('extern crate semio_framework_value_derive as value_derive;\n\n','\n',1)
wr(R+'🦀️.rs',s)
# mirror
s=rd(O+'🪞️mirror/🦀️.rs')
def rep(a,b):
    global s
    assert a in s,a; s=s.replace(a,b)
rep('"../../../../../../../../🦀️.rs"','"@STD"'); rep('"../../../../../../🦀️.rs"','"@ANY"')
rep('"../../../../../../🚪️io/🦀️.rs"','"../../../../🚪️io/🦀️.rs"'); rep('"../../../../../../👁️viewer/🦀️.rs"','"../../../../👁️viewer/🦀️.rs"')
rep('"../../../🦀️.rs"','"../../../../🧬️schema/🧪️tests/🔬️unit/🦀️.rs"')
rep('"../../../../../🔨️modules','"../../../../🧬️schema/🔨️modules'); rep('"../../../../../🧬️mutations','"../../../../🧬️schema/🧬️mutations')
rep('"@STD"','"../../../../../../🦀️.rs"'); rep('"@ANY"','"../../../../🦀️.rs"')
i=s.index('pub use semio_s_artifact_stdio_txt_examples::examples;'); j=s.index('#[path = "."]\npub mod viewer')
s=s[:i]+'pub use semio_s_artifact_stdio_txt_contract::examples;\npub mod editor {\n    pub mod txt {\n        pub use semio_s_artifact_stdio_txt_editor::editor::txt::*;\n    }\n}\n'+s[j:]
wr(R+'🪞️mirror/🦀️.rs',s)
for f in ['Cargo.toml','🦀️.rs','🪞️mirror/🦀️.rs']: os.remove(T+O+f)
# contract
wr(C+'🦀️.rs','''//! 📜️ The artifact kind every surface of `s.stdio.txt` shares, owned below the editor and the runtime.

use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};
use semio_s_artifact_stdio_txt_schema::STDIO_TXT_DOCUMENT_SCHEMA;

/// 🗂️ This artifact's `ArtifactKindSpec`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "s.stdio.txt".into(),
        label: semio_ui_locale::LocalizedLabel::native("Txt", "Txt"),
        source_format: STDIO_TXT_DOCUMENT_SCHEMA.into(),
        component_kind: "stdio".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Text, form: MediaForm::Document },
        schema: STDIO_TXT_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}
''')
wr(C+'📦️packages/🦀️rust/🦀️.rs','''//! 📜️ Lower contract of `semio-s-artifact-stdio-txt` — snapshot, mutation and schema types, the example and edit modes and `artifact_kind()` that both the editor and the runtime build on.

pub use semio_s_artifact_stdio_txt_schema::STDIO_TXT_DOCUMENT_SCHEMA;
pub use schema::diff::TxtDiff;
pub use schema::mutations::TxtMutation;
pub use schema::snapshot::TxtSnapshot;
pub use semio_s_artifact_stdio_txt_examples::examples;

pub mod schema {
    pub use semio_s_artifact_stdio_txt_schema::standards::v_utf_8::subsets::any::schema::*;
    pub use semio_s_artifact_stdio_txt_inferences::standards::v_utf_8::subsets::any::schema::mutation_support;
    pub use semio_s_artifact_stdio_txt_schema::standards::v_utf_8::subsets::any::schema::snapshot;
    pub use semio_s_artifact_stdio_txt_inferences::standards::v_utf_8::subsets::any::schema::inferences;
    pub use semio_s_artifact_stdio_txt_inferences::standards::v_utf_8::subsets::any::schema::diff;
    pub use semio_s_artifact_stdio_txt_mutations::standards::v_utf_8::subsets::any::schema::mutations;
}

pub mod editor {
    pub mod txt {
        pub use semio_s_artifact_stdio_txt_examples::editor::txt::edit_rules;
        pub mod modes {
            pub mod edit {
                pub use semio_s_artifact_stdio_txt_inferences::editor::txt::modes::edit::*;
                pub use semio_s_artifact_stdio_txt_inferences::editor::txt::modes::edit::windows;
            }
        }
    }
}

#[path = "../../🦀️.rs"]
mod kind;
pub use kind::artifact_kind;
''')
HEAD=lambda name,desc:f'''[package]
workspace = "../../../../../../.."
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Component crate of semio-s-artifact-stdio-txt: {desc}"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "🦀️.rs"

'''
wr(C+'📦️packages/🦀️rust/Cargo.toml',HEAD("semio-s-artifact-stdio-txt-contract","contract")+f'''[dependencies]
semio-plugin = {{ workspace = true }}
semio-ui-locale = {fw("🧰️framework/🔨️modules/🖱️ui/🌐️locale")}
semio-s-artifact-stdio-txt-examples = {{ path = "../../../📚️examples/🎬️demo/📦️packages/🦀️rust" }}
semio-s-artifact-stdio-txt-inferences = {{ path = "../../../🧬️schema/💡️inferences/📦️packages/🦀️rust" }}
semio-s-artifact-stdio-txt-mutations = {{ path = "../../../🧬️schema/🧬️mutations/📦️packages/🦀️rust" }}
semio-s-artifact-stdio-txt-schema = {{ path = "../../../🧬️schema/📦️packages/🦀️rust" }}
''')
wr(E+'Cargo.toml',HEAD("semio-s-artifact-stdio-txt-editor","editor")+f'''[dependencies]
pack = {{ workspace = true }}
semio-framework-2d-compute = {fw("🧰️framework/🔨️modules/◻️2d/🧮️compute")}
semio-framework-artifact-reference = {{ workspace = true }}
semio-framework-diagnostic = {fw("🧰️framework/🔨️modules/⚠️diagnostic")}
semio-framework-job = {{ workspace = true }}
semio-framework-value = {fw("🧰️framework/🔨️modules/🌱️value")}
semio-framework-value-derive = {{ workspace = true }}
semio-os-kernel = {{ workspace = true }}
semio-plugin = {{ workspace = true }}
semio-s-artifact-stdio-contract = {{ workspace = true }}
semio-s-artifact-stdio-txt-contract = {{ path = "../../../📜️contract/📦️packages/🦀️rust" }}
semio-ui-locale = {fw("🧰️framework/🔨️modules/🖱️ui/🌐️locale")}

[dev-dependencies]
semio-framework-async-macros = {{ workspace = true }}
semio-os-kernel = {{ workspace = true, features = ["protocol-laws", "mutation-testing"] }}
semio-plugin = {{ workspace = true, features = ["artifact-app-testing"] }}
semio-s-artifact-stdio-contract = {{ workspace = true, features = ["testing"] }}
semio-s-artifact-stdio-txt-test-oracle = {{ path = "../../../../../../../🔮️oracles/📦️packages/🦀️rust" }}
serde_json = {{ workspace = true }}
''')
wr(E+'🦀️.rs','''//! ✏️ Editor of `semio-s-artifact-stdio-txt` — the concrete `TxtEditor` above the shared contract, a path-preserving carve of the artifact root mounts.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_stdio_txt_contract::{artifact_kind, examples, schema, TxtMutation, TxtSnapshot, STDIO_TXT_DOCUMENT_SCHEMA};

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod txt {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_stdio_txt_contract::editor::txt::{edit_rules, modes};
    }
}
''')
# consumer edits
s=rd(A+'🏅️standards/🔖️utf-8/🦀️.rs'.replace(A,'')) if False else rd(X+'🏅️standards/🔖️utf-8/🦀️.rs')
a=s.index("// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9\npub fn artifact_kind()")
b=s.index("//#endregion 🔖️ArtifactKind\n")+len("//#endregion 🔖️ArtifactKind\n")
s=s[:a].rstrip('\n')+'\n'+s[b:]
s=s.replace("//#region 🔖️ArtifactKind\n/// 🗂️ This artifact's `ArtifactKindSpec`.\n","/// 🧱 The runtime assembly the contribution publishes for the stdio registry.\n",1)
old="use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};\n"
assert old in s
s=s.replace(old,"pub use semio_s_artifact_stdio_txt_contract::artifact_kind;\n",1)
wr(X+'🏅️standards/🔖️utf-8/🦀️.rs',s)
s=rd(X+'Cargo.toml')
old='  "'+A.replace(X,'')+'🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust",\n'
assert old in s; s=s.replace(old,'')
anc='  "'+A.replace(X,'')+'📚️examples/🎬️demo/📦️packages/🦀️rust",\n'
s=s.replace(anc,'  "'+A.replace(X,'')+'✏️editor/📦️packages/🦀️rust",\n'+anc)
mu='  "'+A.replace(X,'')+'🧬️schema/🧬️mutations/📦️packages/🦀️rust",\n'
s=s.replace(mu,mu+'  "'+A.replace(X,'')+'🏃️runtime/📦️packages/🦀️rust",\n  "'+A.replace(X,'')+'📜️contract/📦️packages/🦀️rust",\n')
wr(X+'Cargo.toml',s)
p=X+'📦️packages/🦀️rust/Cargo.toml'; s=rd(p)
a='semio-s-artifact-stdio-txt-tests = { path = "../../🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust" }'
assert a in s; wr(p,s.replace(a,'semio-s-artifact-stdio-txt-runtime = { path = "../../🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🏃️runtime/📦️packages/🦀️rust" }'))
wr(X+'🦀️.rs',rd(X+'🦀️.rs').replace('semio_s_artifact_stdio_txt_tests','semio_s_artifact_stdio_txt_runtime'))
p=X+'📦️packages/🦀️rust/📜️script.ts'; s=rd(p)
a='"semio-s-artifact-stdio-txt-schema", "semio-s-artifact-stdio-txt-tests"]'; assert a in s
wr(p,s.replace(a,'"semio-s-artifact-stdio-txt-schema", "semio-s-artifact-stdio-txt-contract", "semio-s-artifact-stdio-txt-editor", "semio-s-artifact-stdio-txt-runtime"]'))
# owners
def ent(name,sub):
    r=A+sub
    return f'    {{\n      "name": "{name}",\n      "root": "{r}",\n      "manifest": "{r}/Cargo.toml",\n      "packages": []\n    }},\n'
s=rd('📋️build-owners.json')
old=ent("semio-s-artifact-stdio-txt-tests","🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust"); assert old in s; s=s.replace(old,'')
ex=ent("semio-s-artifact-stdio-txt-examples","📚️examples/🎬️demo/📦️packages/🦀️rust"); assert ex in s
s=s.replace(ex,ent("semio-s-artifact-stdio-txt-contract","📜️contract/📦️packages/🦀️rust")+ent("semio-s-artifact-stdio-txt-editor","✏️editor/📦️packages/🦀️rust")+ex)
sc=ent("semio-s-artifact-stdio-txt-schema","🧬️schema/📦️packages/🦀️rust"); assert sc in s
s=s.replace(sc,ent("semio-s-artifact-stdio-txt-runtime","🏃️runtime/📦️packages/🦀️rust")+sc)
json.loads(s); wr('📋️build-owners.json',s)
s=rd('🔒️dependencies.json')
l=lambda r:f'        "{A}{r}/Cargo.toml",\n'
old=l('🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust'); assert s.count(old)==1; s=s.replace(old,'')
ex=l('📚️examples/🎬️demo/📦️packages/🦀️rust'); assert s.count(ex)==1
s=s.replace(ex,l('✏️editor/📦️packages/🦀️rust')+l('🏃️runtime/📦️packages/🦀️rust')+ex); json.loads(s); wr('🔒️dependencies.json',s)
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/'
N='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/'
for f in [B+'🧬️schema/🔣️.json',B+'🧪️tests/🔣️release-codegen.json',N+'🎟️admission/🧬️schema/🔣️.json',N+'📏️paths/🧪️tests/🧫️fixtures/🔣️.json']:
    wr(f,rd(f).replace("semio-s-artifact-stdio-txt-tests","semio-s-artifact-stdio-txt-runtime").replace("semio_s_artifact_stdio_txt_tests","semio_s_artifact_stdio_txt_runtime"))
P=N+'📏️paths/🧪️tests/🧫️fixtures/🔣️.json'
blk=lambda n:'    {\n      "packageName": "semio-s-artifact-stdio-txt-%s",\n      "crateName": "semio_s_artifact_stdio_txt_%s",\n      "platform": "wasm32-wasip2",\n      "profile": "prototype"\n    },\n'%(n,n.replace('-','_'))
s=rd(P); assert blk('runtime') in s
s=s.replace(blk('runtime'),'',1)
s=s.replace(blk('examples'),blk('contract')+blk('editor')+blk('examples'),1)
s=s.replace(blk('schema'),blk('runtime')+blk('schema'),1)
json.loads(s); wr(P,s)
