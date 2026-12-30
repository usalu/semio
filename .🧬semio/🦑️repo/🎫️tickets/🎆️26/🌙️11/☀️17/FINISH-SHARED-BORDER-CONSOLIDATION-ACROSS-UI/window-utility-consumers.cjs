const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=require("./window-utility-consumers.json");
  const extra=["✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs", "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/🦀️.rs", "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔺️face-commands/🦀️.rs"];
  for(const file of files) {
    if(fs.readFileSync(file,"utf8").includes(".active_utility_id.as_deref()")) {
      console.error("flat read",file);process.exitCode=1;
    }
  }
  files.push(...extra);
  for(const file of files){
    const tree=parser.parse(fs.readFileSync(file,"utf8"));
    if(tree.rootNode.hasError()){
      const visit=node=>{
        if(node.isMissing()||node.type==="ERROR")console.error(file,node.type,node.startPosition);
        else if(node.hasError())for(const child of node.children)visit(child);
      };
      visit(tree.rootNode);
      process.exitCode=1;
    }
    tree.delete();
  }
  console.log("Parsed",files.length,"Rust sources");
})();
