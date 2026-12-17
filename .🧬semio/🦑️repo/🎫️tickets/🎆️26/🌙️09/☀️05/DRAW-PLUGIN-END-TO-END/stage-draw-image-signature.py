from pathlib import Path
import sys
ticket = Path(sys.argv[1])
path = ticket / "draw-reserved-image-candidate.rs"
before = path.read_text()
after = before

def edit(old, new):
    global after
    assert after.count(old) == 1, old
    after = after.replace(old, new)

edit('type App=EditorApp<DrawingPlayApp>;', '''#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PickerRasterFormat { Png, Jpeg }

/// 🖼️ Authenticates PNG or JPEG with the first file bytes and a compatible picker media type.
fn picker_raster_format(prefix: &[u8], media_type: &str) -> Option<PickerRasterFormat> {
    let unspecified = media_type == "application/octet-stream";
    if (unspecified || media_type == "image/png") && prefix.starts_with(b"\\x89PNG\\r\\n\\x1a\\n") {
        Some(PickerRasterFormat::Png)
    } else if (unspecified || matches!(media_type, "image/jpeg" | "image/jpg")) && prefix.starts_with(b"\\xff\\xd8\\xff") {
        Some(PickerRasterFormat::Jpeg)
    } else {
        None
    }
}

type App=EditorApp<DrawingPlayApp>;''')
edit('pub struct DrawReservedImage{decoder:', 'pub struct DrawReservedImage{format:Option<PickerRasterFormat>,decoder:')
edit('Self{decoder:DrawOriginalPngWork::new()', 'Self{format:None,decoder:DrawOriginalPngWork::new()')
old = '  if stage.asset.is_none()&&stage.publication.is_none(){let jpeg=match input.media_type(){"image/png"=>false,"image/jpeg"=>true,_=>return Err(ValueError::invariant("selected image media type is unsupported").into())};if jpeg{self.jpeg.advance(input,live,&mut stage.asset,cx)?;}else{self.decoder.advance(input,live,&mut stage.asset,cx)?;}return Ok(None);}'
new = '''  if stage.asset.is_none() && stage.publication.is_none() {
   let Some(format) = self.format else {
    let grant = cx.retained_grant();
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<PickerRasterFormat>>(), ..Default::default() };
    if cx.should_yield() || cx.fuel_remaining() < 8 || grant.maximum_depth == 0 || !progress.fits(grant) {
     return Ok(None);
    }
    let media_type = input.media_type();
    let media_class = match media_type {
     "image/png" => "image/png",
     "image/jpeg" => "image/jpeg",
     "image/jpg" => "image/jpg",
     "application/octet-stream" => "application/octet-stream",
     _ => return Err(ValueError::invariant("selected image media type is unsupported").into()),
    };
    let Some(received) = input.current_input(live, cx)? else { return Ok(None); };
    let prefix = received.bytes.original().and_then(|bytes| bytes.retained_bytes().contiguous_at(0)).ok_or_else(|| ValueError::invariant("selected image bytes are absent"))?;
    let format = picker_raster_format(prefix, media_class);
    cx.consume_retained(progress)?;
    cx.consume_fuel(8);
    self.format = Some(format.ok_or_else(|| ValueError::invariant("selected image signature does not match PNG or JPEG"))?);
    return Ok(None);
   };
   match format {
    PickerRasterFormat::Png => { self.decoder.advance(input, live, &mut stage.asset, cx)?; }
    PickerRasterFormat::Jpeg => { self.jpeg.advance(input, live, &mut stage.asset, cx)?; }
   }
   return Ok(None);
  }'''
edit(old, new)
assert path.read_text() == before
path.write_text(after)
