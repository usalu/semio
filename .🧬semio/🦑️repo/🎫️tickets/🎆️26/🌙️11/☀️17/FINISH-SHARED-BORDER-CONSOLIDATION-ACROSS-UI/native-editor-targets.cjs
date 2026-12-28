const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪞️wgpu-agent-shell/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧰️window-actions-and-commands/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🧰️window-actions-and-commands/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/⌨️staging/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-time-travel/🎛️staged-editors/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs"];
  const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/editor-targets.json","utf8"));
  const expected=cases.filter(row=>row.type==="stageCommandArg" && row.commandId.startsWith("os:"));
  const settings=new Map();
  for(const file of files){
    const tree=parser.parse(fs.readFileSync(file,"utf8"));
    if(tree.rootNode.hasError()){
      console.error(file, tree.rootNode.descendantsOfType("ERROR").map(node=>node.startPosition));
      process.exitCode=1;
    }
    const build=tree.rootNode.descendantsOfType("function_item").find(n=>n.childForFieldName("name")?.text==="build_os_commands");
    if(!build){tree.delete();continue;}
    const vector=build.descendantsOfType("macro_invocation").find(n=>n.text.startsWith("vec!["));
    const declarations=parser.parse("fn settings(){let commands="+vector.text.slice(4)+";}");
    if(declarations.rootNode.hasError())throw Error("Invalid settings vector");
    for(const node of declarations.rootNode.descendantsOfType("call_expression")){
      if(node.childForFieldName("function")?.text!=="CommandDefinition::new")continue;
      const id=node.childForFieldName("arguments").namedChildren[0].text.slice(1,-1);
      if(node.parent?.type!=="field_expression")continue;
      const select=node.parent?.parent?.descendantsOfType("call_expression").find(n=>n.childForFieldName("function")?.text==="ActionArgDef::select");
      if(select)settings.set("os:"+id,select.childForFieldName("arguments").namedChildren[0].text.slice(1,-1));
    }
    declarations.delete();
    tree.delete();
  }
  const assert=require("node:assert/strict");
  assert.equal(settings.size,5);
  for(const row of expected)assert.equal(settings.get(row.commandId)===row.argId,row.allowed,JSON.stringify(row));
  assert.deepEqual([...settings.keys()].sort(),expected.filter(row=>row.allowed).map(row=>row.commandId).sort());
  console.log("Parsed",files.length,"Rust sources. Verified",expected.length,"setting argument cases.");
})();
