const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=[
  "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-paint-unit/🎚️number-stepper-slider-and-field-paint-laws/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-paint-unit/🎴️ring-slider-and-icon-select-state-paint-laws/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/📶️progress-celebrate-and-widget-painters/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-layout-unit/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🧱️job-state-and-admission/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🎛️retained-control-commit/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧪️scrub-press/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-events-unit/⌨️widget-keyboard-laws/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧮️layout/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧮️control-commit-rules/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/✍️drag-scroll-and-edit-api/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/⌨️widget-keyboard-and-commit/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🔬️reference/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🎨️node-painting-with-driver/🎚️slider-stepper-and-progress-nodes/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎚️Slider/🎯️targets/🧊️wgpu/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/📜️declaration/🧩️ui-graph/🎚️slider-stepper-and-control-nodes/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/📣️dispatch-and-overlay-api/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🏗️router-construction-and-intents/🦀️.rs",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧲️overlays-drag-and-commands/🦀️.rs"
];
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
