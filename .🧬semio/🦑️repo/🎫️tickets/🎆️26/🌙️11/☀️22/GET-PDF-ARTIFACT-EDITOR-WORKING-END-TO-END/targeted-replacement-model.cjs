const f=require("node:fs"), p=require("node:path"), cp=require("node:child_process");
const [edit,search]=process.argv.slice(2);
const model=p.join(__dirname,"targeted-replacement-model.rs");
const out=p.join(__dirname,"🗑️generated");
function method(source, name) {
  const match=source.match(new RegExp("^(?:pub )?fn "+name+"\\([\\s\\S]*?^\\}","m"));
  if(!match) throw Error("missing "+name);
  return match[0];
}
const after=f.readFileSync(edit,"utf8");
const reversals=[
  [`    let page_range = if let Some((id, _)) = target {
        let index = object_page_index(id).filter(|&index| index < snapshot.pages.len()).ok_or_else(|| fault("the hit to replace is no longer there"))?;
        index..index + 1
    } else { 0..snapshot.pages.len() };
    let layers = layers.map(|toggled| Layers::new(snapshot, toggled));`,
  "    let visible: Option<std::collections::HashSet<String>> = layers.map(|toggled| visible_objects(snapshot, toggled).into_iter().map(|object| object.id).collect());"],
  [`    for page_index in page_range {
        let page = &snapshot.pages[page_index];
        let hidden = layers.as_ref().map(|layers| layers.hidden_operators(&page.content));
        let visibility = layers.as_ref().zip(hidden.as_ref());
        let mut content: Option<Vec<PdfOp>> = None;`,
  `    for (page_index, page) in snapshot.pages.iter().enumerate() {
        let mut content: Vec<PdfOp> = page.content.iter().cloned().collect();
        let mut touched = false;`],
  ["visibility.is_some_and(|(layers, hidden)| layers.hides(snapshot, page, &object, hidden))", "visible.as_ref().is_some_and(|visible| !visible.contains(&object.id))"],
  ["            let mut edited = content.clone().unwrap_or_else(|| page.content.iter().cloned().collect());", "            let mut edited = content.clone();"],
  ["                    content = Some(edited);", "                    content = edited;\n                    touched = true;"],
  ["    let mut display_sheet = None;\n", ""],
  ["        let mut undisplayed = None;\n", ""],
  [`            let undisplayed = undisplayed.get_or_insert_with(|| {
                let sheet = display_sheet.get_or_insert_with(|| PageSheet::arranged(snapshot, PageLayout::COLUMN));
                painted_pages(snapshot, sheet, &[page_index], "").into_iter().next().map_or_else(std::collections::HashSet::new, |(_, painted)| {
                    painted.objects.iter().filter(|object| !object.displayed).map(|object| object.id.clone()).collect()
                })
            });
            if undisplayed.contains(&object.id) { result.refused += 1; continue; }`, "            if !object_displayed(snapshot, &object.id) { result.refused += 1; continue; }"],
  ["        if let Some(content) = content { pages.push(set_content(snapshot, page_index, content)); }", "        if touched { pages.push(set_content(snapshot, page_index, content)); }"],
];
const before=reversals.reduce((source,[current,previous])=>{
  if(source.split(current).length!==2) throw Error("replacement policy baseline anchor changed");
  return source.replace(current,previous);
},method(after,"replace_text"));
const scanner=f.readFileSync(search,"utf8");
for (const [phase,source] of [["before",before],["after",after]]) {
  const generated=p.join(out,"targeted-replacement-"+phase+".rs");
  const runner=p.join(out,"targeted-replacement-"+phase);
  f.writeFileSync(generated,[method(scanner,"fold"),method(scanner,"replaced_text"),method(source,"replace_text")].join("\n"));
  const build=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--test","-Awarnings",model,"-o",runner],{stdio:"inherit",env:{...process.env,PDF_REPLACEMENT_SOURCE:generated}});
  if(build.status!==0) throw Error("compile "+phase+" exit "+build.status);
  const test=cp.spawnSync(runner,[],{encoding:"utf8"});
  process.stdout.write(phase+" "+test.stdout);
  if(phase==="before" && (test.status!==101 || !test.stdout.includes("1 passed; 4 failed"))) throw Error("baseline did not detect the expected regression");
  if(phase==="after" && test.status!==0) throw Error("current behavior failed");
}
