const fs = require('fs');
const path = require('path');
const hub = '🌎️hub/🧩️compositions/🗄️stdio';
const artifacts = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts';
const write = (p, value) => { fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, value); };
const ownerPath = `${hub}/🧩️composition/🔣️.json`;
const owners = JSON.parse(fs.readFileSync(ownerPath));
owners.owners[0].appLibraries = owners.owners[0].appLibraries.filter(row => row.variants.every(variant => variant.startsWith('Md')));
if (!owners.owners.some(row => row.id === 'stdio-text')) owners.owners.splice(1, 0, { id: 'stdio-text', root: '🧩️extensions/🔤️text/🦀️.rs', enum: 'StdioTextApps', label: { en: 'Stdio Text', de: 'Stdio Text' }, main: false, shards: [] });
write(ownerPath, JSON.stringify(owners, null, 2) + '\n');
for (const name of ['🔤️txt', '📰️xml', '🧾️json', '📊️csv', '📑️tsv', '🌐️html']) {
  const file = `${artifacts}/${name}/🧩️composition/🔣️.json`;
  const source = fs.readFileSync(file, 'utf8');
  write(file, source.replaceAll('"owner": "stdio"', '"owner": "stdio-text"'));
}
const extension = `${hub}/🧩️extensions/🔤️text`;
write(`${extension}/📦️packages/🦀️rust/Cargo.toml`, `[package]\nworkspace = "../../../../../.."\nname = "semio-hub-stdio-text"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "Stdio text format apps"\n\n[lints]\nworkspace = true\n\n[package.metadata.semio]\nrole = "hub"\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\nsemio-framework-pack = { path = "../../../../../../../🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust" }\nsemio-framework-value = { path = "../../../../../../../🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust" }\n# 🧩️ Composition Dependencies\n# /🧩️ Composition Dependencies\nsemio-s-artifact-stdio-contract = { workspace = true }\nsemio-framework = { workspace = true }\nsemio-framework-dispatch-macros = { workspace = true }\nsemio-framework-job = { workspace = true }\nsemio-os-kernel = { workspace = true }\nsemio-plugin = { workspace = true }\n\n[package.metadata.semio.preparation]\nscript = "../../../../📦️packages/🦀️rust/📜️script.ts"\ncommand = ["composition", "prepare"]\n`);
write(`${extension}/🧩️component/📦️packages/🦀️rust/Cargo.toml`, `[package]\nworkspace = "../../../../../../.."\nname = "semio-hub-stdio-text-component"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "Stdio text app component"\n\n[lints]\nworkspace = true\n\n[package.metadata.component]\npackage = "semio:stdio-text"\n\n[package.metadata.semio]\nrole = "hub"\ndeployment-directory = "🔤️stdio-text"\ncomponent-kind = "plugin"\ndepends-on = ["stdio"]\n\n# 🧩️ Composition Playgrounds\n# /🧩️ Composition Playgrounds\n\n[package.metadata.semio.sources]\nartifacts = ["../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts"]\n\n[lib]\ncrate-type = ["cdylib"]\npath = "../../🦀️.rs"\n\n[dependencies]\nsemio-framework-pack = { path = "../../../../../../../../🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust" }\nsemio-hub-stdio-text = { path = "../../../📦️packages/🦀️rust" }\nsemio-plugin = { workspace = true }\n`);
const workspace = '🌎️hub/Cargo.toml';
let cargo = fs.readFileSync(workspace, 'utf8');
const member = '    "🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/📦️packages/🦀️rust",';
cargo = cargo.replace(member, `    "🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/📦️packages/🦀️rust",\n    "🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust",\n${member}`);
const dep = 'semio-hub-stdio-image = { path = "../🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/📦️packages/🦀️rust" }';
cargo = cargo.replace(dep, `semio-hub-stdio-text = { path = "../🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/📦️packages/🦀️rust" }\n${dep}`);
write(workspace, cargo);
