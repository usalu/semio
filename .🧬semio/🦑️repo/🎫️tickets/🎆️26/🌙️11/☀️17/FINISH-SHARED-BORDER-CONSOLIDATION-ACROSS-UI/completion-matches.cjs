const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=require("node:child_process").execFileSync("rg",["-l","ArtifactCommandWorkStep","-g","*.rs","."],{encoding:"utf8"}).trim().split(/\r?\n/);
  const {variants}=require("./completion-matches.json");
  const hits=[];
  for(const file of files) {
    const source=fs.readFileSync(file,"utf8");
    if(!source.includes("CompleteDownload"))continue;
    const tree=parser.parse(source);
    for(const node of tree.rootNode.descendantsOfType("match_block")){
      const patterns=node.namedChildren.filter(a=>a.type==="match_arm").map(a=>a.childForFieldName("pattern")?.text);
      if(!patterns.some(p=>p?.includes("ArtifactCommandWorkStep::CompleteDownload"))||patterns.some(p=>/^(?:Ok\()?\s*(?:_|[a-z]\w*)\)?$/.test(p)))continue;
      const covered=new Set(patterns.flatMap(p=>Array.from(p.matchAll(/ArtifactCommandWorkStep::(\w+)/g),m=>m[1])));
      const missing=variants.filter(v=>!covered.has(v));
      if(missing.length)hits.push({file,line:node.startPosition.row+1,missing});
    }
    tree.delete();
  }
  console.log(JSON.stringify(hits));
  if(hits.length)process.exitCode=1;
})();
