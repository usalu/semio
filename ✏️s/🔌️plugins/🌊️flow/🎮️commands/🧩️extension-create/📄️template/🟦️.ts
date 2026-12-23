/** 🧬️ The one template of a Flow extension: every file of a new extension, rendered from its id, titles, icon and the position of its folder. */
import { createHash } from "node:crypto";
import { posix } from "node:path";

export type FlowExtensionSpecV1 = Readonly<{ name: string; en: string; de: string; icon: string; directory: string }>;

const EXAMPLE = Object.freeze({ id: "double", group: "Examples", factor: 2 });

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
  const operator = `${name}.${EXAMPLE.id}`;
  const up = (from: string): string => posix.relative(from, ".");
  const framework = (from: string, path: string): string => `${up(from)}/🧰️framework/${path}`;
  const dependency = (from: string, path: string): string => `path = "${framework(from, `${path}/📦️packages/🦀️rust`)}"`;
  const process = (path: string): string => framework(packageDirectory, `🔨️modules/🏃️process/📦️packages/🟦️typescript/${path}/🟦️.ts`);
  const json = (value: unknown): string => `${JSON.stringify(value, null, 2)}\n`;
  const number = (value: number) => ({ $schema: "number", value });
  const files: [string, string][] = [];

  files.push(["Cargo.toml", workspaceManifest]);

  files.push(["🦀️.rs", `//! ${icon} Flow ${name} extension: ${en}.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use flow_extension_sdk::authoring::{number, outputs, read_number};
use flow_extension_sdk::{extension_manifest, immediate_operator, FlowControl, FlowControlKind, FlowDisplay, FlowDisplayKind, FlowExtensionDefinition, FlowExtensionMembers};
use neural_engine::{ChannelSpec, OperatorImpl, OperatorInfo, Registry};

immediate_operator!(
    /// ✖️ Multiplies a number by two.
    Double, |input| Ok(outputs([("doubled", number(read_number(input, "value")? * ${EXAMPLE.factor}.0)?)]))
);

/// 📦️ Registers all ${name} operators.
pub fn register(registry: &mut Registry) {
    let value = ChannelSpec::named("V", "val", "value", "Value").with_value_types(&["number"]).with_default(number(0.0).expect("channel defaults are finite"));
    let doubled = ChannelSpec::named("D", "dbl", "doubled", "Doubled").with_value_types(&["number"]);
    let info = OperatorInfo {
        id: "${operator}".into(),
        extension: "${name}".into(),
        name: "Double".into(),
        abbreviation: "Dbl".into(),
        icon: "emoji:✖️".into(),
        summary: "Multiplies a number by two".into(),
        inputs: vec![value],
        outputs: vec![doubled],
        group: vec!["${EXAMPLE.group}".into()],
        ..Default::default()
    };
    registry.register_operator(info, vec![OperatorImpl { schemas: Vec::new(), operator: Box::new(Double) }], &["number"]);
    registry.finalize();
}

/// 🌊️ Builds an in-process operator registry for this extension.
pub fn module_registry() -> Registry {
    let mut registry = Registry::new();
    register(&mut registry);
    registry
}

/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    let registry = neural_engine::ColdOwner::new(module_registry());
    let members = FlowExtensionMembers {
        controls: vec![FlowControl { operator: "${operator}".into(), channel: "value".into(), kind: FlowControlKind::Slider, min: Some(0.0), max: Some(100.0), step: Some(1.0), choices: Vec::new(), accept: Vec::new() }],
        displays: vec![FlowDisplay { kind: FlowDisplayKind::Number, operator: Some("${operator}".into()), channel: Some("doubled".into()), value_type: None }],
        ..Default::default()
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

  files.push(["🌐️translations/🔣️.json", json({
    [operator]: {
      name: { en: "Double", de: "Verdoppeln" },
      summary: { en: "Multiplies a number by two", de: "Multipliziert eine Zahl mit zwei" },
      group: { en: EXAMPLE.group, de: "Beispiele" },
      channels: { value: { en: "Value", de: "Wert" }, doubled: { en: "Doubled", de: "Verdoppelt" } },
    },
  })]);

  files.push(["🧪️tests/🧫️fixtures/🔣️.json", json([
    { id: "doubleNormal", operator, input: { value: number(21) }, output: { doubled: number(21 * EXAMPLE.factor) } },
    { id: "doubleEdge", operator, input: {}, output: { doubled: number(0) } },
    { id: "doubleRefusal", operator, input: { value: { $schema: "text", value: "21" } }, refusal: "invalid input: value expects a finite number" },
    { id: "doubleOverflow", operator, input: { value: number(1e308) }, refusal: "invalid input: the result is not a finite number" },
  ])]);

  files.push(["🧪️tests/🔬️unit/🦀️.rs", `//! 🔬️ Shared fixture laws of the ${name} extension: every case through the registry, and every operator has cases, both languages, an icon and value types.

use super::*;
use neural_engine::{ColdOwner, Dictionary};
use semio_framework_pack_json::{self as json, Value as Json};
use semio_framework_value::{FromValue, ToValue};
use std::collections::BTreeSet;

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
                    let number = |value: &Json| value.get("value").and_then(Json::as_f64);
                    assert_eq!(actual.get(channel).and_then(number), number(expected), "{case}");
                }
            }
            Err(error) => assert_eq!(Some(error.to_string().as_str()), row.get("refusal").and_then(Json::as_str), "{case}"),
        }
    }
}

#[test]
fn every_operator_has_cases_translations_an_icon_and_value_types() {
    let manifest = parse(&extension_manifest_json());
    let operators = manifest.get("contributes").unwrap().get("operators").unwrap().as_array().unwrap().clone();
    let translations = parse(include_str!("../../🌐️translations/🔣️.json"));
    let registered: BTreeSet<&str> = operators.iter().map(|operator| string(operator, "id")).collect();
    let rows = fixture();
    assert_eq!(registered, rows.iter().map(|row| string(row, "operator")).collect());
    assert_eq!(registered, translations.as_object().unwrap().iter().map(|(id, _)| id.as_str()).collect());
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
        assert_eq!(translated.iter().map(|(name, _)| name.as_str()).collect::<BTreeSet<_>>(), channels, "{id}");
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
const rows = fixture as unknown as Row[];

function compute(row: Row): Pick<Row, "output" | "refusal"> {
  const value = "value" in row.input ? row.input.value!.value : 0;
  if (typeof value !== "number" || !Number.isFinite(value)) return { refusal: "invalid input: value expects a finite number" };
  const doubled = value * ${EXAMPLE.factor};
  return Number.isFinite(doubled) ? { output: { doubled: { $schema: "number", value: doubled } } } : { refusal: "invalid input: the result is not a finite number" };
}

test("the JavaScript runtime answers every shared case like the fixture", () => {
  for (const row of rows) expect(compute(row), row.id).toEqual(row.output ? { output: row.output } : { refusal: row.refusal });
});

test("every operator of the cases is translated into English and German", () => {
  expect(Object.keys(translations).sort()).toEqual([...new Set(rows.map((row) => row.operator))].sort());
  for (const entry of Object.values(translations)) for (const text of [entry.name, entry.summary, entry.group, ...Object.values(entry.channels)]) expect([Boolean(text.en), Boolean(text.de)]).toEqual([true, true]);
});
`]);

  return new Map(files.sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0)));
}
