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
const raster="🖼️page-picture/🦀️.rs";
replace(raster,"    png_data_url(&raster.finish(COLOR_STEP))","    png_data_url(&raster.finish(COLOR_STEP)?)");
replace(raster,`    /// 🏁️ The finished picture with \`step\` colour levels per channel apart.
    pub fn finish(self, step: f64) -> semio_framework_pixels::RasterImage {
        let picture = self.picture;
        let mut raster = semio_framework_pixels::RasterImage::new(picture.width as u32, picture.height as u32);
        for (index, (rgba, pixel)) in raster.pixels.chunks_exact_mut(4).zip(&picture.pixels).enumerate() {
            let (column, row) = (index % picture.width, index / picture.width);
            let framed = column == 0 || row == 0 || column + 1 == picture.width || row + 1 == picture.height;
            for (byte, value) in rgba.iter_mut().zip(self.border.filter(|_| framed).unwrap_or(*pixel)) { *byte = ((value * 255.0 / step).round() * step).clamp(0.0, 255.0) as u8; }
            rgba[3] = 255;
        }
        raster
    }`,
`    /// 🏁️ Converts the finished picture to opaque RGBA using the supplied colour step.
    pub fn finish(self, step: f64) -> Option<semio_framework_pixels::RasterImage> {
        if !step.is_finite() || step <= 0.0 { return None; }
        let picture = self.picture;
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(picture.pixels.len().checked_mul(4)?).ok()?;
        for (index, pixel) in picture.pixels.into_iter().enumerate() {
            let (column, row) = (index % picture.width, index / picture.width);
            let framed = column == 0 || row == 0 || column + 1 == picture.width || row + 1 == picture.height;
            let [r, g, b] = self.border.filter(|_| framed).unwrap_or(pixel)
                .map(|value| ((value * 255.0 / step).round() * step).clamp(0.0, 255.0) as u8);
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
        Some(semio_framework_pixels::RasterImage { width: picture.width as u32, height: picture.height as u32, pixels })
    }`);
replace("📤️export/🦀️.rs",'        let picture = semio_framework_pixels::encode_png(&draft.raster.finish(1.0)).map_err(|error| fault(error.to_string()))?;',
`        let raster = draft.raster.finish(1.0).ok_or_else(|| fault("there is not enough memory to finish the picture"))?;
        let picture = semio_framework_pixels::encode_png(&raster).map_err(|error| fault(error.to_string()))?;`);
replace("🧪️tests/🔬️unit/🧳️carry-export/🦀️.rs","    let drawn = raster.finish(1.0);",
'    let drawn = raster.finish(1.0).expect("finished raster allocation");');
for(const [file,text] of files)fs.writeFileSync(file,text);
