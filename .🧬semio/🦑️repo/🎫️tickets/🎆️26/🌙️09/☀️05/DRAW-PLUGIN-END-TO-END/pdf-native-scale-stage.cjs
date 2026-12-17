// Opt-in installation of the staged test; default checks only.
const fs = require('fs');
const path = require('path');
const entry = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs";
const target = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests";
const anchor = "#[path = \"🖼️demo-default/🦀️.rs\"]\nmod demo_default;";
const source = fs.readFileSync(entry, 'utf8');
const at = source.indexOf(anchor);
if (at < 0 || source.indexOf(anchor, at + anchor.length) >= 0) throw new Error('test module anchor missing or ambiguous');
for (const name of ['pdf-native-scale-test.rs','pdf-native-scale-fixture.json']) if (fs.existsSync(path.join(target, name))) throw new Error('destination exists: ' + name);
for (const name of ['pdf-native-scale-test.rs','pdf-native-scale-fixture.json']) if (!fs.existsSync(path.join(__dirname, name))) throw new Error('missing staged file: ' + name);
if (process.argv.includes('--apply')) {
 for (const name of ['pdf-native-scale-test.rs','pdf-native-scale-fixture.json']) fs.copyFileSync(path.join(__dirname, name), path.join(target, name), fs.constants.COPYFILE_EXCL);
 fs.writeFileSync(entry, source.replace(anchor, anchor + '\n#[path = "pdf-native-scale-test.rs"]\nmod pdf_native_scale;'));
}
console.log((process.argv.includes('--apply') ? 'Installed' : 'Checked') + ' native scale test stage');
