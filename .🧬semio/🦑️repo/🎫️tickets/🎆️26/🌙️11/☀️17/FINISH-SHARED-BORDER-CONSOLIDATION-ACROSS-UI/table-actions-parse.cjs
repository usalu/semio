const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=["🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📊️table-model/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧮️layout/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🌲️tree-metrics-and-window-measures/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🧪️tests/📊️table-column-model/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🧪️tests/📊️table-row-grid/🦀️.rs"];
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
