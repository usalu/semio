const Parser = require('web-tree-sitter');
const fs = require('node:fs');
const base = '🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/';
const files = ['🧩️components/📐️projection/🦀️.rs','🧩️components/🦀️.rs','🧩️components/🧪️tests/🔬️unit/🦀️.rs','🎛️host/🎬️render/🦀️.rs','🎛️host/🔄️sync-and-overlay/🦀️.rs','🧲️cursors/🦀️.rs','🧲️cursors/🎯️ray-and-component-pick/🦀️.rs','🧲️cursors/🎯️tool-pick/🦀️.rs','🧲️cursors/🔲️marquee/🦀️.rs','🧲️cursors/🕹️gumball-and-brush/🦀️.rs','🧵️interaction/🌪️vortex-relocate-and-terrain/🦀️.rs','🧵️interaction/🧲️handle-drag/🦀️.rs','🧵️interaction/⚙️authority-core/🦀️.rs','🌉️bridge/🖌️overlays-and-gumball/🦀️.rs','🎛️host/🧪️tests/🔬️unit/🕹️gumball-and-authority-laws/🦀️.rs','🎛️host/🧪️tests/🖱️pointer-gestures/🦀️.rs','🎛️host/🧪️tests/🔬️unit/🔲️cursor-and-marquee-laws/🦀️.rs','🌉️bridge/🎞️scene-bridge/🦀️.rs','🌉️bridge/🎥️camera-and-retirement/🦀️.rs','🎛️host/📥️snapshot-and-input/🦀️.rs','🧩️components/🫧️face-overlay-and-fit/🦀️.rs','🧲️handle-drag/🦀️.rs','🎛️host/🧪️tests/🔬️unit/🧲️selection-and-retirement-laws/🦀️.rs','🎛️host/🧪️tests/🔭️unit-2/🌉️scene-bridge-and-camera-laws/🦀️.rs'];
(async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load('node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm'));
  let bad = 0;
  for (const file of files) {
    const tree = parser.parse(fs.readFileSync(base + file, 'utf8'));
    if (tree.rootNode.hasError()) { console.error('parse error:', file, tree.rootNode.toString().slice(0, 1000)); bad++; }
    tree.delete();
  }
  const checked = ['🎛️host/🎬️render/🦀️.rs','🧲️cursors/🦀️.rs','🧲️cursors/🎯️ray-and-component-pick/🦀️.rs','🧲️cursors/🎯️tool-pick/🦀️.rs','🧲️cursors/🔲️marquee/🦀️.rs','🧲️cursors/🕹️gumball-and-brush/🦀️.rs','🧵️interaction/🌪️vortex-relocate-and-terrain/🦀️.rs','🧵️interaction/🧲️handle-drag/🦀️.rs','🧵️interaction/⚙️authority-core/🦀️.rs','🌉️bridge/🖌️overlays-and-gumball/🦀️.rs'];
  for (const file of checked) if (/projection_spec_(ray_from_screen|view_proj|project_point|project_segment)\s*\(/.test(fs.readFileSync(base + file, 'utf8'))) { console.error('direct projection bypass:', file); bad++; }
  const owner = fs.readFileSync(base + '🧩️components/📐️projection/🦀️.rs', 'utf8');
  if (!owner.includes('session.presentation.source_aspect, self.frame_aspect)')) { console.error('accepted frame is not wired'); bad++; }
  const extra = ['🧰️framework/🔨️modules/🖱️ui/🎬️scene/📏️world3d-modelling/🧭️overlay-projection/🦀️.rs','🧰️framework/🔨️modules/🖱️ui/🎬️scene/📏️world3d-modelling/🦀️.rs','🧰️framework/🔨️modules/🖱️ui/🎬️scene/📦️packages/🦀️rust/🦀️.rs','🧰️framework/🔨️modules/🖱️ui/📜️declaration/🧩️ui-graph/🦀️.rs','🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🔬️world3d-modelling-unit/🦀️.rs'];
  for (const file of extra) { const tree = parser.parse(fs.readFileSync(file, 'utf8')); if (tree.rootNode.hasError()) { console.error('parse error:', file); bad++; } tree.delete(); }
  console.log(`parsed ${extra.length} shared Rust files`);
  console.log(`checked ${checked.length} live projection routes and accepted frame`);
  console.log(`parsed ${files.length} Rust files; ${bad} errors`);
  process.exitCode = bad ? 1 : 0;
})().catch(error => { console.error(error); process.exitCode = 1; });
