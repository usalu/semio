/** 🧰 Authors an independently resolved Forms component workspace. */
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const hub = "🌎️hub";
const member = "🧩️compositions/📋️forms";
const root = join(hub,member);
const host = "📦️packages/🦀️rust";
const guest = "🧩️component/📦️packages/🦀️rust";
const files = [join(hub,"Cargo.toml"),join(root,host,"Cargo.toml"),join(root,guest,"Cargo.toml")];
const [hubBefore,hostBefore,guestBefore] = await Promise.all(files.map(file=>readFile(file,"utf8")));
const hubWorkspace = Bun.TOML.parse(hubBefore!).workspace as {dependencies:Record<string,{path?:string}>};
const keys = [
  "semio-framework-artifact-playbook-playbook",
  "semio-framework-async",
  "semio-framework-async-macros",
  "semio-framework-job",
  "semio-plugin",
  "semio-s-artifact-forms-forms",
  "semio-ui-contract",
  "serde",
  "serde_json",
];

const authored = `cargo-features = ["trim-paths"]

[workspace]
resolver = "2"
members = [
    "📦️packages/🦀️rust",
    "🧩️component/📦️packages/🦀️rust",
]

[workspace.metadata.semio.repository]
schema-version = 1
member-manifests = ["**/📦️packages/🦀️rust/Cargo.toml"]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.95"

[workspace.dependencies]
semio-framework-artifact-playbook-playbook = { path = "../../../🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust" }
semio-framework-async = { path = "../../../🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust" }
semio-framework-async-macros = { path = "../../../🧰️framework/🔨️modules/⏳️async/✨️macros/📦️packages/🦀️rust" }
semio-framework-job = { path = "../../../🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust" }
semio-plugin = { path = "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust" }
semio-s-artifact-forms-forms = { path = "../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/📦️packages/🦀️rust" }
semio-ui-contract = { path = "../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/📦️packages/🦀️rust" }
serde = { version = "1.0.228", features = ["derive"] }
serde_json = { version = "1.0.149", features = ["raw_value"] }

[workspace.lints.rust]
future_incompatible = { level = "warn", priority = -1 }
rust_2018_idioms = { level = "warn", priority = -1 }
unsafe_op_in_unsafe_fn = "warn"
unused_lifetimes = "warn"
unused_qualifications = "warn"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
cloned_instead_of_copied = "warn"
inefficient_to_string = "warn"
map_unwrap_or = "warn"
needless_pass_by_value = "warn"
semicolon_if_nothing_returned = "warn"
unnecessary_wraps = "warn"
redundant_clone = "warn"
`;
const formsWorkspace = Bun.TOML.parse(authored).workspace as {dependencies:Record<string,{path?:string}>};
function comparable(spec: {path?:string}, base: string) {
  return {...spec,...spec.path?{path:resolve(base,spec.path)}:{}};
}
for (const name of keys) {
  if (JSON.stringify(comparable(hubWorkspace.dependencies[name]!,hub)) !== JSON.stringify(comparable(formsWorkspace.dependencies[name]!,root))) {
    throw Error(`The inherited Forms dependency changed: ${name}`);
  }
}

function exact(source: string, before: string, after: string) {
  if (source.split(before).length !== 2) throw Error(`Expected one manifest occurrence of ${before}`);
  return source.replace(before,after);
}
const hubAfter =
  exact(
    exact(
      exact(hubBefore!, `    "${member}/${host}",\n    "${member}/${guest}",\n`, ""),
      '    "🧩️compositions/🪵️sourcing",\n',
      `    "${member}",\n    "🧩️compositions/🪵️sourcing",\n`,
    ),
    'exclude-patterns = ["**/🏅️standards/**","**/🔮️oracles/**","**/👽️guest/**"]',
    `exclude-patterns = ["**/🏅️standards/**","**/🔮️oracles/**","**/👽️guest/**","${member}/**"]`,
  );
const hostAfter = exact(hostBefore!, 'workspace = "../../../.."', 'workspace = "../.."');
const guestAfter = exact(guestBefore!, 'workspace = "../../../../.."', 'workspace = "../../.."');

const values = [hubBefore,hostBefore,guestBefore];
for (const [index,file] of files.entries()) {
  if (await readFile(file,"utf8") !== values[index]) throw Error(`Manifest changed before the Forms workspace update: ${file}`);
}
await writeFile(join(root,"Cargo.toml"),authored,{flag:"wx"});
await Promise.all(files.map((file,index)=>writeFile(file,[hubAfter,hostAfter,guestAfter][index]!)));
console.log(`Authored and assigned the Forms workspace: ${root}`);
