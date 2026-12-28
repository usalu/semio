const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const theme="🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css", icons=["activity", "align-start-vertical", "anchor", "arc", "archive", "armchair", "arrow-down-to-line", "arrow-up-right", "baseline", "battery", "beam-arc", "bim-plan", "bim-world", "binary", "box-select", "brick-wall", "cable", "ceiling-scan", "check-circle", "circle-dashed", "clipboard-check", "cloud-sun", "corner-down-right", "cube", "dimension", "door-closed", "door-open", "drawing", "fence", "file-diff", "flag", "flip-horizontal-2", "footprints", "frame", "generation2d", "git-commit-horizontal", "grid", "grid-2x2", "grip-lines", "group", "house", "layout-panel-top", "map-pin", "move-diagonal", "move-diagonal-2", "move-horizontal", "orbit", "package", "paint", "panels-top-left", "pin", "playground", "presentation", "refresh", "remodeling-app", "remodeling-model", "room", "ruler", "scale", "scan-eye", "scan-search", "scissors-line-dashed", "section-line", "section-mark", "sofa", "spiral", "spline", "split", "square-dashed-mouse-pointer", "star", "table", "tag", "target", "text", "thermometer", "transform", "trending-up", "wand-sparkles", "waypoints"];
async function run(){
 const compiler=await require("@tailwindcss/node").compile(fs.readFileSync(theme,"utf8"),{base:path.dirname(path.resolve(theme)),onDependency:()=>{}});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const page=await browser.newPage();
  await page.setContent('<button class="semio-scope" aria-label="Feedback">'+icons.map(id=>'<svg width="16" height="16" data-icon="'+id+'"></svg>').join("")+'</button>');
  await page.addStyleTag({content:compiler.build([])});
  await page.hover("button");
  const states=()=>page.locator("svg").evaluateAll(nodes=>nodes.map(node=>getComputedStyle(node).animationName));
  assert.deepEqual(await states(),icons.map(id=>"icon-"+id));
  await page.emulateMedia({reducedMotion:"reduce"});
  assert.deepEqual(await states(),icons.map(()=>"none"));
  console.log(icons.length,"icon hover and reduced-motion checks passed");
 } finally { await browser.close(); }
}
run().catch(error=>{console.error(error);process.exitCode=1;});
