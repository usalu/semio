const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=["🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🦀️.rs", "🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🎚️controlled-output/🦀️.rs", "🧰️framework/🔨️modules/🌱️value/✨️derive/🛬️receive/🦀️.rs", "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🏗️record-machine/🦀️.rs", "🧰️framework/🔨️modules/🌱️value/✨️derive/🛬️receive/🧪️tests/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🧪️tests/🦀️.rs", "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🪞️projection/🧪️tests/driven.rs"];
  for(const file of files){
    const tree=parser.parse(fs.readFileSync(file,"utf8"));
    if(tree.rootNode.hasError()){
      console.error(file, tree.rootNode.descendantsOfType("ERROR").map(node=>node.startPosition));
      process.exitCode=1;
    }
    tree.delete();
  }
  console.log("Parsed",files.length,"Rust sources");
})();
