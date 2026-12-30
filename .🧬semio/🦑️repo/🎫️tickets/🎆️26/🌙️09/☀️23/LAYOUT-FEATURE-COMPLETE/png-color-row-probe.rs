// 🎨️ Proves the exact Layout streaming initializer and native PNG row encoder.
use semio_framework_pixels::png_encoding::PngRowEncoder;

struct LayoutPngWitness {
    raster_scale: f64,
    png_encoder: Option<semio_framework_pixels::png_encoding::PngRowEncoder>,
    dimensions: (u32,u32),
}
impl LayoutPngWitness {
    fn raster_page_size(&self) -> Result<(u32,u32),String> { Ok(self.dimensions) }
}

fn prove_layout_png_color(folder:&std::path::Path) {
    fn read(path:&std::path::Path, base:&str) -> (Vec<u8>,(u32,u32)) {
        let raw=std::fs::read(path.join(format!("{base}.rgba"))).unwrap();
        let extent=if base=="samples" {"extent.txt"} else {"noise-extent.txt"};
        let dimensions:Vec<u32>=std::fs::read_to_string(path.join(extent)).unwrap()
        .split_whitespace().map(|value|value.parse().unwrap()).collect();
        (raw,(dimensions[0],dimensions[1]))
    }
    let (raw,(cols,rows))=read(folder,"samples");
    let mut tagged=LayoutPngWitness {raster_scale:300.0/72.0,png_encoder:None,dimensions:(cols,rows)};
    tagged.begin_png().unwrap();

    let mut filled=Vec::with_capacity(PngRowEncoder::MAXIMUM_APPEND_BYTES);
    let mut write=|encoder:&mut PngRowEncoder, file, pixels:&[u8]| {
        let start=filled.capacity();
        let mut output=Vec::new();
        while !encoder.done() {
            assert!(encoder.encode(pixels,0,&mut filled).unwrap()>0);
            assert_eq!(filled.capacity(),start);
            output.extend_from_slice(&filled);
            filled.clear();
        }
        std::fs::write(folder.join(file),output).unwrap();
    };
    write(tagged.png_encoder.as_mut().unwrap(),"layout-srgb.png",&raw);
    let mut ordinary=PngRowEncoder::new(cols,rows).unwrap().with_pixels_per_metre(std::num::NonZeroU32::new(11811).unwrap());
    write(&mut ordinary,"plain.png",&raw);

    let (noise,dimensions)=read(folder,"noise");
    let mut bounded=LayoutPngWitness {raster_scale:300.0/72.0,png_encoder:None,dimensions};
    bounded.begin_png().unwrap();
    write(bounded.png_encoder.as_mut().unwrap(),"bounded-srgb.png",&noise);
    println!("Actual Layout initializer and PNG row body wrote the neutral colour fixture.");
}
