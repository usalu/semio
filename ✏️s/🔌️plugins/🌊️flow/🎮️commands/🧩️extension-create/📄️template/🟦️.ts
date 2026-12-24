/** 🧬️ The one template of a Flow extension: every file of a new extension, rendered from its id, titles, icon and the position of its folder. */
import { createHash } from "node:crypto";
import { posix } from "node:path";

export type FlowExtensionSpecV1 = Readonly<{ name: string; en: string; de: string; icon: string; directory: string }>;

const EXAMPLE = Object.freeze({ factor: 2, units: ["pieces", "metres"] });

type TextPair = { en: string; de: string };
const pair = (en: string, de: string): TextPair => ({ en, de });

/** 🌐️ The English and German texts of every operator, value type and template of the extension `name`. */
function translationsOf(name: string): Record<string, { name: TextPair; summary: TextPair; group?: TextPair; channels?: Record<string, TextPair>; choices?: Record<string, TextPair> }> {
  const numbers = pair("Numbers", "Zahlen"), amounts = pair("Amounts", "Mengen"), amount = pair("Amount", "Menge"), number = pair("Number", "Zahl");
  return {
    [`${name}.double`]: { name: pair("Double", "Verdoppeln"), summary: pair("Multiplies a number by two", "Multipliziert eine Zahl mit zwei"), group: numbers, channels: { value: pair("Value", "Wert"), doubled: pair("Doubled", "Verdoppelt") } },
    [`${name}.toAmount`]: { name: pair("To Amount", "Zur Menge"), summary: pair("Turns a number into an amount", "Macht aus einer Zahl eine Menge"), group: amounts, channels: { number, amount } },
    [`${name}.fromAmount`]: { name: pair("To Number", "Zur Zahl"), summary: pair("Turns an amount into a number", "Macht aus einer Menge eine Zahl"), group: amounts, channels: { amount, number } },
    [`${name}.label`]: { name: pair("Label", "Beschriftung"), summary: pair("Writes an amount with its unit", "Schreibt eine Menge mit ihrer Einheit"), group: amounts, channels: { amount, unit: pair("Unit", "Einheit"), label: pair("Label", "Beschriftung") }, choices: { pieces: pair("Pieces", "Stück"), metres: pair("Metres", "Meter") } },
    [`${name}.amount`]: { name: amount, summary: pair("A counted or measured quantity", "Eine gezählte oder gemessene Größe") },
    [`${name}.quadruple`]: { name: pair("Quadruple", "Vervierfachen"), summary: pair("Doubles a number twice", "Verdoppelt eine Zahl zweimal") },
  };
}

/** 📇️ What the extension `name` contributes, as its own test and the registry's shared lifecycle cases read it. */
export function flowExtensionExampleManifestV1(name: string, en: string): Record<string, unknown> {
  const amount = `${name}.amount`;
  const channel = (code: string, short: string, id: string, fullName: string, valueType: string) => ({ code, abbreviation: short, name: id, fullName, cardinality: "!", valueTypes: [valueType] });
  const operator = (id: string, title: string, group: string, inputs: object[], outputs: object[]) => ({ id: `${name}.${id}`, extension: name, name: title, abbreviation: title.slice(0, 3), icon: "emoji:🧩️", summary: title, group: [group], inputs, outputs });
  return {
    schema: "flow.extension",
    id: name,
    name: en,
    version: "0.1.0",
    activationEvents: ["onStartup"],
    contributes: {
      schemas: [{ id: amount, module: name, name: "Amount", icon: "emoji:📦️", summary: "A counted or measured quantity", fields: [] }],
      operators: [
        operator("double", "Double", "Numbers", [channel("V", "val", "value", "Value", "number")], [channel("D", "dbl", "doubled", "Doubled", "number")]),
        operator("fromAmount", "To Number", "Amounts", [channel("A", "amt", "amount", "Amount", amount)], [channel("N", "num", "number", "Number", "number")]),
        operator("label", "Label", "Amounts", [channel("A", "amt", "amount", "Amount", amount), channel("U", "unit", "unit", "Unit", "text")], [channel("L", "lbl", "label", "Label", "text")]),
        operator("toAmount", "To Amount", "Amounts", [channel("N", "num", "number", "Number", "number")], [channel("A", "amt", "amount", "Amount", amount)]),
      ],
      conversions: [{ from: "number", to: amount, operator: `${name}.toAmount` }, { from: amount, to: "number", operator: `${name}.fromAmount` }],
      controls: [{ operator: `${name}.double`, channel: "value", kind: "slider", min: 0, max: 100, step: 1 }, { operator: `${name}.label`, channel: "unit", kind: "choice", choices: [...EXAMPLE.units] }],
      displays: [{ kind: "number", operator: `${name}.double`, channel: "doubled" }, { kind: "text", operator: `${name}.label`, channel: "label" }, { kind: "number", valueType: amount }],
      templates: [{ id: `${name}.quadruple`, tree: { neurons: [{ id: "first", kind: `${name}.double`, params: {} }, { id: "second", kind: `${name}.double`, params: {} }], synapses: [{ id: "between", from: "first", to: "second", fromPort: "doubled", toPort: "value" }] } }],
      translations: translationsOf(name),
    },
  };
}

const workspaceManifest = `cargo-features = [ "trim-paths" ]

[workspace]
resolver = "2"
members = [
    "📦️packages/🦀️rust",
    "🧩️component/📦️packages/🦀️rust",
]
exclude = [
    "**/🏅️standards/**",
    "**/🏭️bridge/**",
    "**/👽️guest/**",
    "**/🔮️oracles/**",
]
dependencies = { }

[workspace.metadata.semio.repository]
schema-version = 1
exclude-patterns = [
  "**/🏅️standards/**",
  "**/👽️guest/**",
  "**/🔮️oracles/**",
  "**/🏭️bridge/**"
]
member-manifests = [ "**/📦️packages/🦀️rust/Cargo.toml" ]

  [workspace.package]
  version = "0.1.0"
  edition = "2021"
  rust-version = "1.95"

[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "warn"
unused_lifetimes = "warn"
unused_qualifications = "warn"

  [workspace.lints.rust.future_incompatible]
  level = "warn"
  priority = -1

  [workspace.lints.rust.rust_2018_idioms]
  level = "warn"
  priority = -1

[workspace.lints.clippy]
cloned_instead_of_copied = "warn"
inefficient_to_string = "warn"
map_unwrap_or = "warn"
needless_pass_by_value = "warn"
semicolon_if_nothing_returned = "warn"
unnecessary_wraps = "warn"
redundant_clone = "warn"

  [workspace.lints.clippy.all]
  level = "warn"
  priority = -1
`;

/** 📐️ Renders every file of one extension as `path inside its folder → content`; `directory` is the extension's folder relative to the repository root. */
export function renderFlowExtensionV1(spec: FlowExtensionSpecV1): ReadonlyMap<string, string> {
  const { name, en, de, icon, directory } = spec;
  const packageDirectory = `${directory}/📦️packages/🦀️rust`;
  const componentDirectory = `${directory}/🧩️component/📦️packages/🦀️rust`;
  const crate = `semio-s-plugin-flow-${name}`;
  const module = crate.replaceAll("-", "_");
  const pluginId = `flow-extension-${name}`;
  const amount = `${name}.amount`;
  const up = (from: string): string => posix.relative(from, ".");
  const framework = (from: string, path: string): string => `${up(from)}/🧰️framework/${path}`;
  const dependency = (from: string, path: string): string => `path = "${framework(from, `${path}/📦️packages/🦀️rust`)}"`;
  const process = (path: string): string => framework(packageDirectory, `🔨️modules/🏃️process/📦️packages/🟦️typescript/${path}/🟦️.ts`);
  const json = (value: unknown): string => `${JSON.stringify(value, null, 2)}\n`;
  const number = (value: number) => ({ $schema: "number", value });
  const text = (value: string) => ({ $schema: "text", value });
  const quantity = (value: number) => ({ $schema: amount, value });
  const files: [string, string][] = [];

  files.push(["Cargo.toml", workspaceManifest]);

  files.push(["🦀️.rs", `//! ${icon} Flow ${name} extension: ${en}.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use flow_extension_sdk::authoring::{number, outputs, read_number, read_text, text};
use flow_extension_sdk::{extension_manifest, immediate_operator, FlowControl, FlowControlKind, FlowConversion, FlowDisplay, FlowDisplayKind, FlowExtensionDefinition, FlowExtensionMembers, FlowTemplate};
use neural_engine::{Atom, ChannelSpec, Dictionary, EvalError, FieldSpec, Neuron, OperatorImpl, OperatorInfo, Registry, Schema, Synapse, Tree, Value};
use semio_framework_value::ValueType;

/// 📦️ The value type this extension adds.
const AMOUNT: &str = "${amount}";

/// 🧮️ Builds an amount and refuses infinities and undefined results.
fn amount(value: f64) -> Result<Value, EvalError> {
    if !value.is_finite() {
        return Err(EvalError::InvalidInput("the result is not a finite number".into()));
    }
    Ok(Value::Dictionary(Dictionary::with_schema(AMOUNT).insert("value", Value::Atom(Atom::Decimal(value)))))
}

immediate_operator!(
    /// ✖️ Multiplies a number by two.
    Double, |input| Ok(outputs([("doubled", number(read_number(input, "value")? * ${EXAMPLE.factor}.0)?)]))
);

immediate_operator!(
    /// 📥️ Turns a number into an amount.
    ToAmount, |input| Ok(outputs([("amount", amount(read_number(input, "number")?)?)]))
);

immediate_operator!(
    /// 📤️ Turns an amount into a number.
    FromAmount, |input| Ok(outputs([("number", number(read_number(input, "amount")?)?)]))
);

immediate_operator!(
    /// 🏷️ Writes an amount with its unit.
    Label, |input| {
        let (quantity, unit) = (read_number(input, "amount")?, read_text(input, "unit")?);
        if ![${EXAMPLE.units.map((unit) => `"${unit}"`).join(", ")}].contains(&unit) {
            return Err(EvalError::InvalidInput(format!("unit {unit} is not a choice")));
        }
        Ok(outputs([("label", text(format!("{quantity} {unit}")))]))
    }
);

/// 🧾️ Describes one operator of this extension.
fn operator_info(id: &str, name: &str, group: &str, inputs: Vec<ChannelSpec>, outputs: Vec<ChannelSpec>) -> OperatorInfo {
    OperatorInfo { id: format!("${name}.{id}"), extension: "${name}".into(), name: name.into(), abbreviation: name.chars().take(3).collect(), icon: "emoji:🧩️".into(), summary: name.into(), inputs, outputs, group: vec![group.into()], ..Default::default() }
}

/// 📦️ Registers the value type and all operators of ${name}.
pub fn register(registry: &mut Registry) {
    registry.register_schema(Schema { id: AMOUNT.into(), module: "${name}".into(), name: "Amount".into(), icon: "emoji:📦️".into(), summary: "A counted or measured quantity".into(), fields: vec![FieldSpec::new("value", ValueType::Decimal)] });
    let finite = |value: Result<Value, EvalError>| value.expect("channel defaults are finite");
    let numeric = |code: &str, short: &str, id: &str, title: &str| ChannelSpec::named(code, short, id, title).with_value_types(&["number"]);
    let quantity = || ChannelSpec::named("A", "amt", "amount", "Amount").with_value_types(&[AMOUNT]);
    let operators: [(OperatorInfo, Box<dyn neural_engine::Operator>); 4] = [
        (operator_info("double", "Double", "Numbers", vec![numeric("V", "val", "value", "Value").with_default(finite(number(0.0)))], vec![numeric("D", "dbl", "doubled", "Doubled")]), Box::new(Double)),
        (operator_info("toAmount", "To Amount", "Amounts", vec![numeric("N", "num", "number", "Number").with_default(finite(number(0.0)))], vec![quantity()]), Box::new(ToAmount)),
        (operator_info("fromAmount", "To Number", "Amounts", vec![quantity().with_default(finite(amount(0.0)))], vec![numeric("N", "num", "number", "Number")]), Box::new(FromAmount)),
        (operator_info("label", "Label", "Amounts", vec![quantity().with_default(finite(amount(0.0))), ChannelSpec::named("U", "unit", "unit", "Unit").with_value_types(&["text"]).with_default(text("${EXAMPLE.units[0]}"))], vec![ChannelSpec::named("L", "lbl", "label", "Label").with_value_types(&["text"])]), Box::new(Label)),
    ];
    for (info, operator) in operators {
        registry.register_operator(info, vec![OperatorImpl { schemas: Vec::new(), operator }], &[]);
    }
    registry.finalize();
}

/// 🌊️ Builds an in-process operator registry for this extension.
pub fn module_registry() -> Registry {
    let mut registry = Registry::new();
    register(&mut registry);
    registry
}

/// 🧬️ The template: two doubling nodes in a row.
fn quadruple() -> FlowTemplate {
    let node = |id: &str| Neuron { id: id.into(), kind: "${name}.double".into(), params: Dictionary::new(), tree: None };
    let wire = Synapse { id: "between".into(), from: "first".into(), to: "second".into(), from_port: "doubled".into(), to_port: "value".into() };
    FlowTemplate { id: "${name}.quadruple".into(), tree: Tree { neurons: vec![node("first"), node("second")], synapses: vec![wire] } }
}

/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    let registry = neural_engine::ColdOwner::new(module_registry());
    let conversion = |from: &str, to: &str, operator: &str| FlowConversion { from: from.into(), to: to.into(), operator: format!("${name}.{operator}") };
    let control = |operator: &str, channel: &str, kind: FlowControlKind| FlowControl { operator: format!("${name}.{operator}"), channel: channel.into(), kind, min: None, max: None, step: None, choices: Vec::new(), accept: Vec::new() };
    let display = |operator: &str, channel: &str, kind: FlowDisplayKind| FlowDisplay { kind, operator: Some(format!("${name}.{operator}")), channel: Some(channel.into()), value_type: None };
    let members = FlowExtensionMembers {
        conversions: vec![conversion("number", AMOUNT, "toAmount"), conversion(AMOUNT, "number", "fromAmount")],
        controls: vec![FlowControl { min: Some(0.0), max: Some(100.0), step: Some(1.0), ..control("double", "value", FlowControlKind::Slider) }, FlowControl { choices: vec![${EXAMPLE.units.map((unit) => `"${unit}".into()`).join(", ")}], ..control("label", "unit", FlowControlKind::Choice) }],
        displays: vec![display("double", "doubled", FlowDisplayKind::Number), display("label", "label", FlowDisplayKind::Text), FlowDisplay { kind: FlowDisplayKind::Number, operator: None, channel: None, value_type: Some(AMOUNT.into()) }],
        templates: vec![quadruple()],
    };
    extension_manifest(FlowExtensionDefinition { id: "${name}", name: "${en}", version: env!("CARGO_PKG_VERSION"), registry: &registry, translations_json: include_str!("🌐️translations/🔣️.json"), members }).expect("the translations file of this extension is readable")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// 🧩️ Runtime-installable flow extension bundle for \`${name}\`.
pub mod extension_guest {
    use super::{extension_manifest_json, module_registry};
    use flow_extension_sdk::flow_extension_topic;
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    /// 🚚️ The bundle that the component exports.
    pub fn bundle() -> ExtensionBundle {
        let topic = flow_extension_topic(&extension_manifest_json());
        ExtensionBundle::new("${pluginId}", semio_plugin::LocalizedLabel::native("${en}", "${de}"), env!("CARGO_PKG_VERSION"))
            .extends("flow")
            .depends_on("flow", semio_framework::tree_pin!())
            .mode(ExecutionMode::Linked)
            .contributes_topic(topic.topic, topic.payload)
            .resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry()))
            .owned_handler("evaluate")
    }
}
`]);

  files.push(["📦️packages/🦀️rust/🦀️.rs", `//! 📦️ Package glue — wiring only. Domain lives at owner 🦀️.rs.

#[path = "../../🦀️.rs"]
mod component;
pub use component::*;
`]);

  files.push(["📦️packages/🦀️rust/Cargo.toml", `[package]
workspace = "../.."
name = "${crate}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Flow ${en} extension"

[lints]
workspace = true

[package.metadata.semio]
role = "extension"

[lib]
path = "🦀️.rs"

[dependencies]
flow_extension_sdk = { ${dependency(packageDirectory, "🛍️products/💻️os/🔨️modules/🌊️flow")}, package = "semio-os-flow" }
neural_engine = { ${dependency(packageDirectory, "🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine")}, package = "semio-os-kernel-neural-engine" }
semio-framework = { path = "${framework(packageDirectory, "📦️packages/🦀️rust")}" }
semio-framework-value = { ${dependency(packageDirectory, "🔨️modules/🌱️value")} }
semio-plugin = { ${dependency(packageDirectory, "🛍️products/💻️os/🔨️modules/🔌️plugin")} }

[dev-dependencies]
semio-framework-pack-json = { ${dependency(packageDirectory, "🔨️modules/🎒️pack/🔤️json")} }
`]);

  files.push(["📦️packages/🦀️rust/📋️project.json", json({
    name: `@semio-tech/${pluginId}-rust`,
    $schema: framework(packageDirectory, "🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json"),
    namedInputs: {
      default: [`{workspaceRoot}/${directory}/**/*.rs`, "{projectRoot}/**/*"],
      nativeSources: [`{workspaceRoot}/${posix.dirname(posix.dirname(directory))}/**/*.{ts,tsx,json,semio,wit,sql}`, `{workspaceRoot}/${componentDirectory}/**/*`],
    },
    targets: {
      test: { executor: "repo:script", outputs: [], options: { cwd: packageDirectory, command: "repo ./📜️script.ts test", forwardAllArgs: true } },
      package: {
        executor: "repo:script",
        options: { cwd: packageDirectory, command: "repo ./📜️script.ts package", forwardAllArgs: true },
        cache: true,
        outputs: [`{workspaceRoot}/.cache/b/p/m/browser/{options.env.SEMIO_BUILD_MODE}/packages/${createHash("sha256").update(componentDirectory).digest("hex").slice(0, 24)}`],
        inputs: ["production", "^production", ...["🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/**/*.ts", "🔨️modules/🎒️pack/**/*.ts", "🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/**/*.ts", "🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/**/*"].map((path) => `{workspaceRoot}/🧰️framework/${path}`)],
      },
    },
  })]);

  files.push(["📦️packages/🦀️rust/📜️script.ts", `#!/usr/bin/env repo
/** 📦️ Extension package router: \`repo ./📜️script.ts <test|package>\`. */
import { join } from "node:path";
import { packageAdmittedExtensionComponentV1 } from "@semio-tech/process/extension-package";
import { scriptCompilerAdmissionControlV1 } from "${process("🏗️build/🎟️capacity")}";
import { BundleScript, runScriptMain, ScriptRouter, receiveScriptProcessInvocation } from "${process("🧭️routing")}";
import { resolveTestLevel } from "${process("🧪️testing/🎚️budget")}";
import { runAdmittedCargoPackageTestsV1 } from "${process("🧪️testing/🦀️cargo")}";

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runAdmittedCargoPackageTestsV1(["${crate}"], this.repoRoot, this.invocation, rest);
  }
}

class PackageScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("package writes the build-owned deliverable and accepts no output override");
    await packageAdmittedExtensionComponentV1({ invocation: this.invocation, control: scriptCompilerAdmissionControlV1(this.invocation, "component:package", 0), componentDir: join(import.meta.dir, "../../🧩️component/📦️packages/🦀️rust"), repoRoot: this.repoRoot });
  }
}

const router = new ScriptRouter(import.meta.dir).register("test", TestScript).register("package", PackageScript);
await receiveScriptProcessInvocation(process.env, (original) => runScriptMain(router, { invocation: original, defaultCommand: "test" }));
`]);

  files.push(["🧩️component/🦀️.rs", `//! ${icon} The \`${pluginId}\` extension component: the one cdylib of \`${crate}\`, holding only its entry point.

semio_plugin::extension_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, ${module}::extension_guest::bundle);
`]);

  files.push(["🧩️component/📦️packages/🦀️rust/Cargo.toml", `[package]
workspace = "../../.."
name = "${crate}-component"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "The \`${pluginId}\` extension component: the one cdylib of \`${crate}\`, holding only its entry point"

[lints]
workspace = true

[package.metadata.component]
package = "semio:${pluginId}"

[package.metadata.semio]
role = "extension"
deployment-directory = "${icon}${pluginId}"
component-kind = "extension"
extends = "flow"
contributes = ["flow.extension"]
activates-on = ["on-node-kind:${name}"]

[lib]
crate-type = ["cdylib"]
path = "../../🦀️.rs"

[dependencies]
semio-framework-pack = { ${dependency(componentDirectory, "🔨️modules/🎒️pack")} }
${crate} = { path = "../../../📦️packages/🦀️rust" }
semio-plugin = { ${dependency(componentDirectory, "🛍️products/💻️os/🔨️modules/🔌️plugin")} }
`]);

  files.push(["🌐️translations/🔣️.json", json(translationsOf(name))]);

  files.push(["🧪️tests/🧫️fixtures/📇️manifest/🔣️.json", json(flowExtensionExampleManifestV1(name, en))]);

  const refusal = (key: string) => `invalid input: ${key} expects a finite number`;
  files.push(["🧪️tests/🧫️fixtures/🔣️.json", json([
    { id: "doubleNormal", operator: `${name}.double`, input: { value: number(21) }, output: { doubled: number(21 * EXAMPLE.factor) } },
    { id: "doubleEdge", operator: `${name}.double`, input: {}, output: { doubled: number(0) } },
    { id: "doubleRefusal", operator: `${name}.double`, input: { value: text("21") }, refusal: refusal("value") },
    { id: "doubleOverflow", operator: `${name}.double`, input: { value: number(1e308) }, refusal: "invalid input: the result is not a finite number" },
    { id: "toAmountNormal", operator: `${name}.toAmount`, input: { number: number(3) }, output: { amount: quantity(3) } },
    { id: "toAmountRefusal", operator: `${name}.toAmount`, input: { number: text("3") }, refusal: refusal("number") },
    { id: "fromAmountNormal", operator: `${name}.fromAmount`, input: { amount: quantity(2.5) }, output: { number: number(2.5) } },
    { id: "fromAmountEdge", operator: `${name}.fromAmount`, input: {}, output: { number: number(0) } },
    { id: "labelNormal", operator: `${name}.label`, input: { amount: quantity(3), unit: text("metres") }, output: { label: text("3 metres") } },
    { id: "labelEdge", operator: `${name}.label`, input: {}, output: { label: text("0 pieces") } },
    { id: "labelRefusal", operator: `${name}.label`, input: { unit: text("miles") }, refusal: "invalid input: unit miles is not a choice" },
  ])]);

  files.push(["🧪️tests/🔬️unit/🦀️.rs", `//! 🔬️ Shared fixture laws of the ${name} extension: every case through the registry, and every operator has cases, both languages, an icon and value types.

use super::*;
use neural_engine::{ColdOwner, Dictionary};
use semio_framework_pack_json::{self as json, Value as Json};
use semio_framework_value::{FromValue, ToValue};
use std::collections::BTreeSet;

/// 🧬️ The operators this extension writes itself; the engine adds one named like each value type.
fn own_operators(manifest: &Json) -> Vec<Json> {
    let list = |member: &str| manifest.get("contributes").unwrap().get(member).unwrap().as_array().unwrap().clone();
    let schemas = list("schemas");
    list("operators").into_iter().filter(|operator| !schemas.iter().any(|schema| string(schema, "id") == string(operator, "id"))).collect()
}

/// 🔎️ The parts of a manifest that say what it contributes, comparable between two writers.
fn declared(manifest: &Json) -> Vec<String> {
    let contributes = manifest.get("contributes").unwrap();
    let list = |member: &str| contributes.get(member).unwrap().as_array().unwrap().clone();
    let said = |value: &Json, keys: &[&str]| keys.iter().map(|key| value.get(key).map_or_else(String::new, |held| held.as_f64().map_or_else(|| json::to_string(held), |number| number.to_string()))).collect::<Vec<_>>().join(" ");
    let mut rows = vec![said(manifest, &["schema", "id", "name", "version", "activationEvents"])];
    rows.extend(list("schemas").iter().map(|schema| format!("schema {}", said(schema, &["id"]))));
    for operator in own_operators(manifest) {
        let ports = |side: &str| operator.get(side).unwrap().as_array().unwrap().iter().map(|channel| said(channel, &["name", "valueTypes"])).collect::<Vec<_>>().join(", ");
        rows.push(format!("operator {} {} -> {}", said(&operator, &["id", "group"]), ports("inputs"), ports("outputs")));
    }
    rows.extend(list("conversions").iter().map(|row| format!("conversion {}", said(row, &["from", "to", "operator"]))));
    rows.extend(list("controls").iter().map(|row| format!("control {}", said(row, &["operator", "channel", "kind", "min", "max", "step", "choices"]))));
    rows.extend(list("displays").iter().map(|row| format!("display {}", said(row, &["kind", "operator", "channel", "valueType"]))));
    for template in list("templates") {
        let tree = template.get("tree").unwrap();
        let part = |member: &str, keys: &[&str]| tree.get(member).unwrap().as_array().unwrap().iter().map(|row| said(row, keys)).collect::<Vec<_>>().join(", ");
        rows.push(format!("template {} {} | {}", said(&template, &["id"]), part("neurons", &["id", "kind"]), part("synapses", &["from", "to", "fromPort", "toPort"])));
    }
    rows.sort();
    rows
}

#[test]
fn the_manifest_contributes_exactly_what_its_fixture_says() {
    let manifest = parse(&extension_manifest_json());
    let expected = parse(include_str!("../🧫️fixtures/📇️manifest/🔣️.json"));
    assert_eq!(declared(&manifest), declared(&expected));
    let typed = |value: &Json| json::from_json_str::<flow_extension_sdk::FlowTranslations>(&json::to_string(value.get("contributes").unwrap().get("translations").unwrap()), json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(typed(&manifest), typed(&expected));
}

fn parse(source: &str) -> Json {
    json::parse(source, json::JsonMemberPolicy::Reject).unwrap()
}

fn fixture() -> Vec<Json> {
    parse(include_str!("../🧫️fixtures/🔣️.json")).as_array().unwrap().clone()
}

fn string<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("{key} is missing"))
}

#[test]
fn every_shared_case_matches_through_the_registry() {
    let registry = ColdOwner::new(module_registry());
    for row in fixture() {
        let (case, operator) = (string(&row, "id"), string(&row, "operator"));
        let info = &registry.operator(operator).unwrap_or_else(|| panic!("{case}: unknown operator")).info;
        let input = neural_engine::inject_channel_defaults(Dictionary::from_value(json::to_dsl_value(row.get("input").unwrap())).unwrap(), info);
        match registry.dispatch_cold(operator, input) {
            Ok(output) => {
                let actual = json::from_dsl_value(&output.to_value());
                for (channel, expected) in row.get("output").unwrap_or_else(|| panic!("{case}: unexpected output")).as_object().unwrap().iter() {
                    let given = actual.get(channel).unwrap_or_else(|| panic!("{case}: {channel} is missing"));
                    let read = |value: &Json| (value.get("$schema").and_then(Json::as_str).map(str::to_owned), value.get("value").and_then(Json::as_f64), value.get("value").and_then(Json::as_str).map(str::to_owned));
                    assert_eq!(read(given), read(expected), "{case}");
                }
            }
            Err(error) => assert_eq!(Some(error.to_string().as_str()), row.get("refusal").and_then(Json::as_str), "{case}"),
        }
    }
}

#[test]
fn every_operator_has_cases_translations_an_icon_and_value_types() {
    let manifest = parse(&extension_manifest_json());
    let operators = own_operators(&manifest);
    let translations = parse(include_str!("../../🌐️translations/🔣️.json"));
    let registered: BTreeSet<&str> = operators.iter().map(|operator| string(operator, "id")).collect();
    let rows = fixture();
    assert_eq!(registered, rows.iter().map(|row| string(row, "operator")).collect());
    let contributed = |member: &str| manifest.get("contributes").unwrap().get(member).unwrap().as_array().unwrap().iter().map(|entry| string(entry, "id").to_owned()).collect::<Vec<_>>();
    let named: BTreeSet<String> = ["operators", "schemas", "templates"].into_iter().flat_map(contributed).collect();
    assert_eq!(named, translations.as_object().unwrap().iter().map(|(id, _)| id.to_string()).collect());
    let typed = |source: &str| json::from_json_str::<flow_extension_sdk::FlowTranslations>(source, json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(typed(&json::to_string(manifest.get("contributes").unwrap().get("translations").unwrap())), typed(include_str!("../../🌐️translations/🔣️.json")));
    for operator in &operators {
        let id = string(operator, "id");
        assert!(string(operator, "icon").starts_with("emoji:"), "{id}");
        let entry = translations.get(id).unwrap();
        let mut texts = vec![entry.get("name").unwrap(), entry.get("summary").unwrap(), entry.get("group").unwrap()];
        let mut channels = BTreeSet::new();
        for side in ["inputs", "outputs"] {
            for spec in operator.get(side).unwrap().as_array().unwrap() {
                let name = string(spec, "name");
                assert!(channels.insert(name), "{id}: {name} is both input and output");
                assert!(!spec.get("valueTypes").unwrap().as_array().unwrap().is_empty(), "{id}.{name} has no value type");
            }
        }
        let translated = entry.get("channels").unwrap().as_object().unwrap();
        assert_eq!(translated.iter().map(|(name, _)| name).collect::<BTreeSet<_>>(), channels, "{id}");
        texts.extend(translated.iter().map(|(_, text)| text));
        for text in texts {
            for language in ["en", "de"] {
                assert!(!string(text, language).is_empty(), "{id}: {language}");
            }
        }
    }
}
`]);

  files.push(["🧪️tests/🟦️.ts", `/** 🔮️ Computes the shared ${name} cases with the JavaScript runtime as an independent check of the Rust operators. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";
import translations from "../🌐️translations/🔣️.json";

type Wire = { $schema: string; value: unknown };
type Row = { id: string; operator: string; input: Record<string, Wire>; output?: Record<string, Wire>; refusal?: string };
type Text = { en: string; de: string };
const rows = fixture as unknown as Row[];

function compute(row: Row): Pick<Row, "output" | "refusal"> {
  const operator = row.operator.slice("${name}.".length);
  const key = operator === "double" ? "value" : operator === "toAmount" ? "number" : "amount";
  const value = key in row.input ? row.input[key]!.value : 0;
  if (typeof value !== "number" || !Number.isFinite(value)) return { refusal: \`invalid input: \${key} expects a finite number\` };
  if (operator === "label") {
    const unit = row.input.unit?.value ?? "${EXAMPLE.units[0]}";
    return ${JSON.stringify(EXAMPLE.units)}.includes(unit as string) ? { output: { label: { $schema: "text", value: \`\${String(value)} \${unit}\` } } } : { refusal: \`invalid input: unit \${unit} is not a choice\` };
  }
  const result = operator === "double" ? value * ${EXAMPLE.factor} : value;
  if (!Number.isFinite(result)) return { refusal: "invalid input: the result is not a finite number" };
  if (operator === "toAmount") return { output: { amount: { $schema: "${amount}", value: result } } };
  return { output: { [operator === "double" ? "doubled" : "number"]: { $schema: "number", value: result } } };
}

test("the JavaScript runtime answers every shared case like the fixture", () => {
  for (const row of rows) expect(compute(row), row.id).toEqual(row.output ? { output: row.output } : { refusal: row.refusal });
});

test("every operator of the cases is translated into English and German", () => {
  const texts = translations as unknown as Record<string, { name: Text; summary: Text; group?: Text; channels?: Record<string, Text>; choices?: Record<string, Text> }>;
  expect(Object.keys(texts)).toEqual(expect.arrayContaining([...new Set(rows.map((row) => row.operator))]));
  for (const entry of Object.values(texts)) for (const text of [entry.name, entry.summary, ...(entry.group ? [entry.group] : []), ...Object.values(entry.channels ?? {}), ...Object.values(entry.choices ?? {})]) expect([Boolean(text.en), Boolean(text.de)]).toEqual([true, true]);
});
`]);

  return new Map(files.sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0)));
}
