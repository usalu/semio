const Parser=require("web-tree-sitter");
const fs=require("node:fs");
(async()=>{
  await Parser.init();
  const parser=new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const files=["🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🔬️unit/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/📣️events-and-errors/🦀️.rs", "🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs", "🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🦀️.rs", "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🧪️tests/🔬️unit/🦀️.rs", "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs", "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🦀️.rs", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/🧭️vector-reference-and-colour-input-builders/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/🧪️tests/🔬️unit/🦀️.rs", "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🦀️.rs", "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📊️table/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🏷️action-outcome-and-labels/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️tool-run-part-1/📖️reader-windows-and-panel-fixtures/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🔬️unit/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🧪️tests/♿️retained-section-accessibility/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🎞️media-transport-and-node-from-record/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs", "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧳️snapshot-root/🌐️retained-uri/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🪣️host-retirement-fill-and-stroke-laws/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs", "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🧪️tests/🦀️.rs", "🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🔬️plane-unit/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🦀️.rs", "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🛬️receiving/🧪️tests/🦀️.rs", "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎟️work/🧪️tests/📥️bank/🦀️.rs"];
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
