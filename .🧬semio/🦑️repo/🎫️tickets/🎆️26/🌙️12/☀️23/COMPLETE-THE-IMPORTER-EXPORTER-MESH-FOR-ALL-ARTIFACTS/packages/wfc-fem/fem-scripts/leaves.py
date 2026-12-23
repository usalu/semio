"""Writes the thin stdio leaves of both FEM artifacts and mounts them in the two io crate roots."""
import os
root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
# kind -> (emoji dir, standard, module)
KINDS = {
    "csv": ("📊️csv", "rfc4180", "v_rfc4180"), "xlsx": ("📕️xlsx", "ecma-376", "v_ecma_376"), "svg": ("🎨️svg", "1.1", "v1_1"),
    "dxf": ("🖋️dxf", "r12", "v_r12"), "dwg": ("🖊️dwg", "ac1024", "v_ac1024"), "pdf": ("📖️pdf", "1.7", "v1_7"), "png": ("📷️png", "1.2", "v1_2"),
    "gltf": ("🧊️gltf", "2.0", "v2_0"), "ply": ("🧱️ply", "1.0", "v1_0"), "ifc": ("🏗️ifc", "4x3", "v4x3"),
}
TEXT = {"csv", "svg", "dxf", "ifc", "obj", "stl"}
ARTIFACTS = {
    "◻️2d": ("2d", "Fem2d", ["xlsx", "svg", "dxf", "dwg", "pdf", "png"], ["csv", "xlsx", "dxf"]),
    "🧊️3d": ("3d", "Fem3d", ["xlsx", "gltf", "ply", "png", "dxf", "dwg", "ifc"], ["csv", "xlsx", "dxf", "dwg", "ifc"]),
}
for folder, (dim, name, exports, imports) in ARTIFACTS.items():
    base = f"{root}/{folder}/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io"
    snapshot = f"semio_s_artifact_fem_{dim}_model::standards::v1::subsets::any::schema::snapshot::{name}Snapshot"
    mounts = {}
    for direction, kinds in (("export", exports), ("import", imports)):
        for kind in kinds:
            emoji, standard, module = KINDS[kind]
            Kind = kind.capitalize()
            sub = "📤️export/🧵️serializers" if direction == "export" else "📥️import/🧩️deserializers"
            rel = f"{sub}/🗿️artifacts/{emoji}/🔖️{standard}/✳️any/🦀️.rs"
            path = f"{base}/{rel}"
            dialect = f'Dialect {{ artifact_kind: "s.stdio.{kind}", standard: StandardId("{standard}"), subset: SubsetId::ANY }}'
            if direction == "export":
                variant = "Text" if kind in TEXT else "Binary"
                payload = "IoPayload::Text(String::from_utf8(file.bytes).map_err(|error| refused(error.to_string()))?)" if kind in TEXT else "IoPayload::Binary(file.bytes)"
                text = f'''//! 📤️ fem{dim} → {kind}: the file [`export_file`](crate::standards::v1::subsets::any::io::exchange::export_file) writes, with its notices as warnings.

use {snapshot};
use semio_os_kernel::io::io_mechanism::{{ArchiveChildren, Serializer}};
use {{semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult}};
use {{semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId}};

/// 🎯️ The foreign dialect this leaf writes.
pub const {kind.upper()}_DIALECT: Dialect = {dialect};

fn refused(message: String) -> IoError {{
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("fem{dim}→{kind}: {{message}}")))
}}

/// 🧵️ `s.fem.fem{dim}@1/*` → `s.stdio.{kind}@{standard}/*`.
pub struct {name}Into{Kind};

impl Serializer<{name}Snapshot> for {name}Into{Kind} {{
    const INTO: Dialect = {kind.upper()}_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &{name}Snapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {{
        let file = crate::standards::v1::subsets::any::io::exchange::export_file(from, "{kind}").map_err(|notice| refused(notice.text.en))?;
        let diagnostics = file.notices.iter().map(|notice| semio_framework_diagnostic::Diagnostic::warning(notice.code.0.clone(), semio_framework_diagnostic::TextSpan::at(1, 1), notice.text.en.clone())).collect();
        Ok(IoOutcome {{ value: {payload}, diagnostics }})
    }}
}}
'''
                type_name = f"{name}Into{Kind}"
            else:
                type_name = f"{Kind}Into{name}"
                sniff = "IoPayload::Binary(bytes) if bytes.starts_with(b\"PK\") => Confidence::Low," if kind == "xlsx" else ("IoPayload::Binary(bytes) if bytes.starts_with(b\"AC10\") => Confidence::Low," if kind == "dwg" else "IoPayload::Text(_) => Confidence::Low,")
                text = f'''//! 📥️ fem{dim} ← {kind}: the model [`import_file`](crate::standards::v1::subsets::any::io::exchange::import_file) makes of an empty model, with its notices as warnings.

use {snapshot};
use semio_os_kernel::io::io_mechanism::Deserializer;
use {{semio_framework::io_schema::Confidence, semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult}};
use {{semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId}};

/// 🎯️ The foreign dialect this leaf reads.
pub const {kind.upper()}_DIALECT: Dialect = {dialect};

/// 🧩️ `s.stdio.{kind}@{standard}/*` → `s.fem.fem{dim}@1/*`.
pub struct {type_name};

impl Deserializer<{name}Snapshot> for {type_name} {{
    const FROM: Dialect = {kind.upper()}_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn sniff(payload: &IoPayload) -> Confidence {{
        match payload {{
            {sniff}
            _ => Confidence::None,
        }}
    }}
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<{name}Snapshot> {{
        let bytes = match payload {{
            IoPayload::Text(text) => text.as_bytes(),
            IoPayload::Binary(bytes) => bytes,
        }};
        let empty = semio_s_artifact_fem_{dim}_model::standards::v1::subsets::any::io::text::snapshot::empty_fem{dim}_snapshot();
        let file = "{'nodes' if kind == 'csv' else 'model'}.{kind}";
        let (value, notices) = crate::standards::v1::subsets::any::io::exchange::import_file(&empty, file, bytes).map_err(|notice| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{kind}→fem{dim}: {{}}", notice.text.en))))?;
        let diagnostics = notices.into_iter().map(|notice| semio_framework_diagnostic::Diagnostic::warning(notice.code.0, semio_framework_diagnostic::TextSpan::at(1, 1), notice.text.en)).collect();
        Ok(IoOutcome {{ value, diagnostics }})
    }}
}}
'''
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "w").write(text)
            mounts.setdefault(direction, []).append((kind, module, rel))
    lib = f"{base}/📦️packages/🦀️rust/🦀️.rs"
    source = open(lib).read()
    for direction, rows in mounts.items():
        block = "".join(f'''                                #[path = "."]
                                pub mod {kind} {{
                                    #[path = "."]
                                    pub mod {module} {{
                                        #[path = "."]
                                        pub mod any {{
                                            #[path = "../../{rel}"]
                                            mod component;
                                            pub use component::*;
                                        }}
                                    }}
                                }}
''' for kind, module, rel in rows if f"../../{rel}" not in source)
        group = "serializers" if direction == "export" else "deserializers"
        head = f'pub mod {direction} {{'
        at = source.index("pub mod artifacts {", source.index(f"pub mod {group} {{", source.index(head)))
        at = source.index("\n", at) + 1
        source = source[:at] + block + source[at:]
    if "pub mod exchange" not in source:
        at = source.index("                    #[path = \".\"]\n                    pub mod import {")
        source = source[:at] + '                    #[path = "../../🔀️exchange/🦀️.rs"]\n                    pub mod exchange;\n' + source[at:]
    if "pub mod files" not in source:
        at = source.index('#[path = "."]\npub mod standards')
        source = source[:at] + '#[path = "../../../../../../../../../⚙️engine/🔀️exchange/🦀️.rs"]\npub mod files;\n\n' + source[at:]
    open(lib, "w").write(source)
