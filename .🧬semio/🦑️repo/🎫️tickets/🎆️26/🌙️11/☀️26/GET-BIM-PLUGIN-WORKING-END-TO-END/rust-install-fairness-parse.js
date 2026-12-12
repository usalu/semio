const Parser=require("web-tree-sitter"),fs=require("node:fs"),path=require("node:path");
const base=".cache/b/d/m/j",candidates=fs.readdirSync(base).map(name=>path.join(base,name,"node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")),wasm=candidates.find(file=>fs.existsSync(file));
if(!wasm)throw Error("registered Rust parser missing");
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(wasm));
for(const file of ["🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs","🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛠️install-priority/🦀️.rs"]){
 const tree=parser.parse(fs.readFileSync(file,"utf8"));if(tree.rootNode.hasError())throw Error(`Rust parse failed: ${file}`);console.log(`parsed ${file}`);
}
