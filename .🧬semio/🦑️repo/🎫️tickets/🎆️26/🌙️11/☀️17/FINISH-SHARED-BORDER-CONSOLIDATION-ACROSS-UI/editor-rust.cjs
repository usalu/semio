const fs = require("node:fs");
const Parser = require("web-tree-sitter");
async function main() {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  let errors=0;
  for(const file of process.argv.slice(2)){
    const tree=parser.parse(fs.readFileSync(file,"utf8"));
    function check(node) {
      if(node.type==="ERROR" || node.isMissing()){
        if(errors++<8) console.error(file.split("/").slice(-2).join("/"),node.startPosition,node.text.slice(0,100));
      }else if(node.hasError()) for(const child of node.children) check(child);
    }
    check(tree.rootNode);
    tree.delete();
  }
  console.log(process.argv.length-2,"Rust sources parsed,",errors,"syntax errors");
  if(errors)process.exitCode=1;
}
main().catch(e=>{console.error(e.message);process.exitCode=1});
