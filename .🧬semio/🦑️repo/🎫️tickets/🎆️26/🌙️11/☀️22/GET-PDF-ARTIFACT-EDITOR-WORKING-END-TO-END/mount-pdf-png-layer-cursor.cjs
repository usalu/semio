const fs=require("node:fs");
const path=require("node:path");
const [page]=process.argv.slice(2);
const files=new Map();
function replace(name,before,after) {
  const full=path.join(page,name);
  const old=files.get(full) ?? fs.readFileSync(full,"utf8");
  if(old.split(before).length!==2)throw Error("Source changed: "+name+" / "+before.slice(0,68));
  files.set(full,old.replace(before,after));
}
const cache="🗺️scene/🧊️paint-cache/🦀️.rs";
replace(cache,"    pub objects: Vec<PaintedObject>,","    pub objects: std::sync::Arc<Vec<PaintedObject>>,");
const scene="🗺️scene/🦀️.rs";
replace(scene,"        for object in &painted.objects {","        for object in painted.objects.iter() {");
replace(scene,"    let painted = Rc::new(Painted { objects, placed,","    let painted = Rc::new(Painted { objects: std::sync::Arc::new(objects), placed,");
const exportPath="📤️export/🦀️.rs";
replace(exportPath,"use semio_plugin::ArtifactApp;","use semio_plugin::ArtifactApp;\nuse std::sync::Arc;");
replace(exportPath,`struct PageDraft {
    raster: PageRaster,
    layers: Vec<Value>,
    drawn: usize,
}
`,
`struct PageDraft {
    raster: PageRaster,
    objects: Arc<Vec<PaintedObject>>,
    object: usize,
    layer: usize,
}

impl PageDraft {
    /// 🖌️ Advances through borrowed layers in paint order, including empty objects in the work budget.
    fn draw(&mut self, pixels: usize) -> Result<bool, ()> {
        let mut visited = 0usize;
        while visited < pixels {
            let Some(object) = self.objects.get(self.object) else { break };
            if let Some(layer) = object.layers.get(self.layer) {
                visited = visited.saturating_add(self.raster.draw_export(layer)?.max(1));
                self.layer += 1;
            } else {
                visited += 1;
                self.object += 1;
                self.layer = 0;
            }
        }
        Ok(self.object == self.objects.len())
    }
}
`);
replace(exportPath,"            self.draft = Some(PageDraft { raster, layers: painted.objects.iter().flat_map(|object| object.layers.iter().cloned()).collect(), drawn: 0 });",
"            self.draft = Some(PageDraft { raster, objects: Arc::clone(&painted.objects), object: 0, layer: 0 });");
replace(exportPath,`        let mut visited = 0;
        while draft.drawn < draft.layers.len() && visited < pixels {
            let Ok(count) = draft.raster.draw_export(&draft.layers[draft.drawn]) else {
                self.failed = true;
                self.effects.clear();
                self.bundle = None;
                return Err(png_export_image_fault());
            };
            visited += count.max(1);
            draft.drawn += 1;
        }
        if draft.drawn < draft.layers.len() { return Ok(None); }`,
`        let Ok(done) = draft.draw(pixels) else {
            self.failed = true;
            self.effects.clear();
            self.bundle = None;
            return Err(png_export_image_fault());
        };
        if !done { return Ok(None); }`);
replace(exportPath,`        export.draft = Some(PageDraft { raster, layers: vec![json!({"image":{"src":"data:image/jpeg;base64,abc"},"width":10.0,"height":10.0})], drawn: 0 });`,
`        let object = PaintedObject {
            id: "image".into(),
            kind: ObjectKind::Image,
            bounds: [0.0, 0.0, 10.0, 10.0],
            displayed: true,
            frame: [0.0, 0.0, 10.0, 10.0],
            clip: [0.0, 0.0, 10.0, 10.0],
            layers: vec![json!({"image":{"src":"data:image/jpeg;base64,abc"},"width":10.0,"height":10.0})],
        };
        export.draft = Some(PageDraft { raster, objects: Arc::new(vec![object]), object: 0, layer: 0 });`);
for (const [file,text] of files) fs.writeFileSync(file,text);
