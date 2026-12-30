const fs = require('node:fs');
const path = require('node:path');
const { createTwoFilesPatch } = require('diff');
const root = process.cwd();
const base = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/';
const image = base + '🖼️images/🦀️.rs';
const lift = base + '⬇️lift/🪟️resources-and-fonts/🦀️.rs';
const changes = [
  [image, 'pub fn lift_image(id: &str, dict: &[PdfDictEntry], data: &[u8], filters:', 'pub fn lift_image(id: &str, dict: &[PdfDictEntry], data: Vec<u8>, filters:', 1],
  [image, 'snapshot::stream_bytes(data), filters: Vec::new()', 'snapshot::stream_bytes(&data), filters: Vec::new()', 1],
  [image, 'snapshot::stream_bytes(data),filters:filters.to_vec()', 'snapshot::stream_bytes(&data),filters:filters.to_vec()', 1],
  [image, 'lift_image(id, &dict, &data.to_vec_owner(), &filters,', 'lift_image(id, &dict, data.to_vec_owner(), &filters,', 1],
  [image, 'sampled_artifact_reference(dict,data,filters)?', 'sampled_artifact_reference(dict,&data,filters)?', 1],
  [image, 'admit_packed_samples(image.width,image.height,image.components(),image.depth(),data.to_vec())?', 'admit_packed_samples(image.width,image.height,image.components(),image.depth(),data)?', 1],
  [lift, 'lift_image(&id, dict, &data.to_vec_owner(), filters,', 'lift_image(&id, dict, data.to_vec_owner(), filters,', 1],
];
const modes = process.argv.slice(2);
if (!modes.length || modes.some(x => !['--check','--parse'].includes(x))) throw Error('usage: image-handoff-draft.cjs --check [--parse]');
const paths = [...new Set(changes.map(row => row[0]))];
const before = Object.fromEntries(paths.map(f => [f,fs.readFileSync(path.join(root,f),'utf8')]));
const after = {...before};
for (const [file, old, next, count] of changes) {
  const found = after[file].split(old).length - 1;
  if (found !== count) throw Error('anchor mismatch ' + file + ': expected ' + count + ', found ' + found + ': ' + old);
  after[file] = after[file].split(old).join(next);
}
const countCalls = (source) => (source.match(/\blift_image\s*\(/g) || []).length;
if (countCalls(after[image]) !== 2 || countCalls(after[lift]) !== 1) throw Error('unexpected lift_image callsites in target owners');
if (!after[image].includes('PdfPackedSamples::new(&data, width, height, components, bits)')) throw Error('packed sample validation anchor missing');
if (modes.includes('--check')) {
  const output = path.join(__dirname,'🗑️generated','image-handoff-draft.patch');
  fs.mkdirSync(path.dirname(output),{recursive:true});
  fs.writeFileSync(output, paths.map(f => createTwoFilesPatch('a/'+f,'b/'+f,before[f],after[f],'','',{context:3})).join(''));
  console.log('exact anchors matched; draft patch:',output);
}
if (modes.includes('--parse')) {
  (async () => {
    const Parser = require('web-tree-sitter'); await Parser.init();
    const grammar = await Parser.Language.load(path.join(root,'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm'));
    const parser = new Parser(); parser.setLanguage(grammar);
    for (const [file, name] of [[image,'lift_image'],[lift,'lift_x_object_claimed']]) {
      const tree = parser.parse(after[file]);
      const found = tree.rootNode.descendantsOfType('function_item').filter(n => n.childForFieldName('name')?.text === name);
      if (found.length !== 1 || found[0].hasError()) throw Error('Rust grammar rejected changed function '+name);
      console.log('Rust tree-sitter parsed changed function:',name);
    }
  })().catch(error => { console.error(error); process.exitCode = 1; });
}
