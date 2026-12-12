import pathlib, re, sys
here = pathlib.Path(__file__).parent
root = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🧩️extensions")
helpers = [block for block in (here / "gen-extension-helpers.rs.txt").read_text().split("\n\n") if block.strip()]
quantities = ["Depth", "Height", "MaxDimension", "MinDimension", "Width"]
specs = {
    "metal": ("🔩️metal", "Metal", "Metall", "wrench", "Process Metal Machines", "Prozess Metallmaschinen", "metal-shop"),
    "wood": ("🪵️wood", "Wood", "Holz", "beam", "Process Wood Machines", "Prozess Holzmaschinen", "wood-shop"),
    "concrete": ("🧱️concrete", "Concrete", "Beton", "slab", "Process Concrete Machines", "Prozess Betonmaschinen", "concrete-shop"),
    "robotic": ("🤖️robotic", "Robotic", "Robotik", "cpu", "Process Robotic Machines", "Prozess Robotermaschinen", "robotic-cell"),
}
def fn_name(block):
    match = re.search(r"^(?:pub )?fn (\w+)", block, re.M)
    return match.group(1) if match else None
for cid, (folder, en, de, icon, bundle_en, bundle_de, shop) in specs.items():
    body = (here / "catalog-bodies" / f"{cid}.rs.txt").read_text()
    typ = f"{en}Catalog"
    used = {"text"}
    included = []
    text = body
    changed = True
    while changed:
        changed = False
        for block in helpers:
            name = fn_name(block)
            if block in included:
                continue
            is_type = block.startswith("type Text") or "type Text" in block.split("\n")[0]
            if name is None or re.search(rf"\b{name}\(", text) or (name is None):
                included.append(block); text += block; changed = True
    helper_text = "\n\n".join(b for b in helpers if b in included)
    uses_quantities = ", ".join(q for q in quantities if re.search(rf"\b{q}\b", re.sub(r"StockQuantity::\w+", "", body)))
    names = ["Capability", "CapabilityDuration", "CapabilityParameter", "CapabilityRule", "CatalogText", "Comparison", "MachineCatalog", "MeasureRecipe", "ParameterUnit", "PlacementQuantity", "RuleOperand", "RuleSeverity", "StockQuantity", "WorkshopMachine"]
    out = f'''//! 🧩️ Process {cid} machine catalog extension — contributes {shop} machines to `process3d-play`.

use semio_plugin::ExtensionBundle;
use semio_s_artifact_process_process3d_model::snapshot::{{{", ".join(names)}}};
use Comparison::{{AtLeast, AtMost}};
use StockQuantity::{{{uses_quantities}}};

//#region 🔖️Catalog
pub struct {typ};

{helper_text}

{body}
impl MachineCatalog for {typ} {{
    fn catalog_id(&self) -> &str {{
        "{cid}"
    }}

    fn label(&self) -> &CatalogText {{
        static LABEL: std::sync::OnceLock<CatalogText> = std::sync::OnceLock::new();
        LABEL.get_or_init(|| text(("{en}", "{de}")))
    }}

    fn icon_id(&self) -> &str {{
        "{icon}"
    }}

    fn machines(&self) -> Vec<WorkshopMachine> {{
        machines()
    }}
}}

pub fn catalog() -> {typ} {{
    {typ}
}}
//#endregion 🔖️Catalog

//#region 🔖️Bundle
const EXTENSION_ID: &str = "process-extension-{cid}";
const HOST_APP_ID: &str = "process3d-play";

fn catalog_text_value(label: &CatalogText) -> semio_framework_value::DslValue {{
    semio_framework_value::DslValue::object([
        ("en".to_string(), semio_framework_value::DslValue::String(label.en.clone())),
        ("de".to_string(), semio_framework_value::DslValue::String(label.de.clone())),
    ])
}}

// 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires a
// plain sync fn). `.mode`/`.contributes_topic` are still `fn` in
// `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's path_scope);
// bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request asking the SDK
// owner to revert those two (plus `TopicContribution::new`) to sync directly, matching the sibling
// reversion already applied to `ExtensionBundle::new`/`.extends`/`.depends_on` in that same impl block.
pub fn bundle() -> ExtensionBundle {{
    let catalog = {typ};
    let bundle = ExtensionBundle::new(EXTENSION_ID, semio_plugin::LocalizedLabel::native("{bundle_en}", "{bundle_de}"), env!("CARGO_PKG_VERSION")).extends("process").depends_on("process", semio_framework::tree_pin!());
    let bundle = bundle.mode(semio_plugin::ExecutionMode::Declarative);
    bundle.contributes_topic(
        "process.machines",
        semio_framework_value::DslValue::object([
            ("appId".to_string(), semio_framework_value::DslValue::String(HOST_APP_ID.to_string())),
            ("moduleId".to_string(), semio_framework_value::DslValue::String(catalog.catalog_id().to_string())),
            ("label".to_string(), catalog_text_value(catalog.label())),
            ("iconId".to_string(), semio_framework_value::DslValue::String(catalog.icon_id().to_string())),
            ("machinesJson".to_string(), semio_framework_value::DslValue::String(semio_framework_pack_json::to_json_string(&catalog.machines()))),
        ]),
    )
}}

//#endregion 🔖️Bundle

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
'''
    (root / folder / "🦀️.rs").write_text(out)
    print(cid, "ok")
