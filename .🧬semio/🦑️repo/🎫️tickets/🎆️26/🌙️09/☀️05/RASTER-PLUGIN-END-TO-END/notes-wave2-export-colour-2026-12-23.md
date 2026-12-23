# Wave 2: export with scale, colour profiles, 16 to 8 bit (2026-12-23)

`PX` = `🧰️framework/🔨️modules/🔲️pixels`. `X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. `W` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster` (raster workspace).

Written during a build round: **only new files; nothing is mounted, no existing file was edited, no Rust was compiled or run.** Until the edits below are applied, none of the three features reaches a user.

## Confirmed in source

- No export size option exists. `ImageExportWork` feeds composite bands straight to the row encoder.
- No decoder reads a profile; import stores `icc: None` and keeps the raw samples.
- PNG reduces 16 bit by truncation (`sample >> 8`) in `PX/🧮️png-filters-and-samples`, in the TS twin, and in stdio's PNG codec. TIFF refuses 16 bit.
- Import writes `bit_depth: properties.bit_depth` (16, 1, 2, 4) although the frame is RGBA8.

## New files

- `PX/📤️export/📏️scale/`: crate `semio-framework-pixels-export-scale` (`ScaleRequest`, `ScaledBands`), schema (JSON, Rust, TS, GraphQL, proto), TS twin, fixture, tests.
- `PX/🌈️colour/`: crate `semio-framework-pixels-colour` (`transform_for`, `ColourTransform`, `ColourRefusal`, `reduce_16`), containers, profile, schema, TS twin, fixture and generator, tests.
- `PX/🗂️tiff/📥️decode/🎚️deep/`: 16-bit TIFF rows (child module) and test.
- `PX/📷️png/📥️decode/🧪️tests/🔬️deep/🦀️.rs`: 16-bit PNG test.
- `X/✏️editor/📤️export/🧵️work/📏️scale/🦀️.rs`: scaled export inside `ImageExportWork`.
- `X/✏️editor/🎞️reserved-import/🪜️base64/🎨️colour/`: profile conversion inside `PngIngress` and test.

## Decisions

- Size: `percent` (1 to 1600) or `width`/`height` (aspect kept; both = fit inside), `pixelated` = nearest, otherwise Lanczos3. Reduction above 64x, sides above 16384 or above 64 Mi pixels are refused.
- Profiles: RGB matrix/TRC and grey. Everything else (LUT only, CMYK, Lab, device link, grey/RGB mismatch) and damaged profiles **refuse the import** with an EN/DE notice. A profile that changes no sample by more than 1 is ignored, so sRGB files keep their exact bytes.
- 16-bit images with a profile are reduced first and converted afterwards.
- TIFF palette entries stay as they are (`>> 8`), matching libtiff.

## Tests run (Bun 1.4.2)

- `PX/📤️export/📏️scale/🧪️tests/🟦️.ts` 3 pass (sizes against sharp, banded equals whole-image, Lanczos within 3 of libvips).
- `PX/🌈️colour/🧪️tests/🟦️.ts` 5 pass (PNG RGB and grey, JPEG, TIFF, WebP profiles within 2, JPEG within 4, of libvips; refusals; 16 bit against pngjs; TIFF samples as libtiff reads them).
- These test the TS twins and the fixtures, not the Rust.

`sharp` truncates 16 to 8, so the 16-bit oracle is `pngjs`.

## Edits to existing files

### 1. Registration

Root `Cargo.toml` and `🧰️framework/Cargo.toml` members (beside the export crate):

```
…/🔲️pixels/📤️export/📏️scale/📦️packages/🦀️rust
…/🔲️pixels/🌈️colour/📦️packages/🦀️rust
```

`W/Cargo.toml`:

```toml
[workspace.dependencies.semio-framework-pixels-export-scale]
path = "../../../../../🧰️framework/🔨️modules/🔲️pixels/📤️export/📏️scale/📦️packages/🦀️rust"

[workspace.dependencies.semio-framework-pixels-colour]
path = "../../../../../🧰️framework/🔨️modules/🔲️pixels/🌈️colour/📦️packages/🦀️rust"
```

`📋️build-owners.json`: rows `semio-framework-pixels-export-scale` and `semio-framework-pixels-colour`, shaped like `semio-framework-pixels-export`.

`[dependencies]`:
- `X/✏️editor/📦️packages/🦀️rust/Cargo.toml`: `semio-framework-pixels-export-scale = { workspace = true }`
- `X/✏️editor/🎞️reserved-import/🪜️base64/📦️packages/🦀️rust/Cargo.toml`: `semio-framework-pixels-colour = { workspace = true }`
- `X/🚪️io/📦️packages/🦀️rust/Cargo.toml`: `semio-framework-pixels-colour = { workspace = true }`

Then update both lock files.

### 2. PNG and stdio rounding

`PX/🧮️png-filters-and-samples/🦀️.rs`, `scale_to_8`, and `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/🚪️io/🖼️unpack-and-ancillary/🦀️.rs`, `scale_to_8`:

```rust
        16 => ((sample + 128) / 257) as u8,
```

Check the stdio tests for truncated expectations after this.

`PX/📷️png/📥️decode/🟦️.ts`, `scale`: `return depth===16?Math.floor((v+128)/257):…` (rest unchanged).

`PX/📷️png/📥️decode/🧪️tests/🟦️.ts` line 27: `v=>v>>>8` becomes `v=>Math.floor((v+128)/257)`.

Both fixtures `PX/📷️png/📥️decode/🧪️tests/🧫️fixtures/🔣️.json` and `PX/🖼️image/📥️decode/🧪️tests/🧫️fixtures/🔣️.json`: the rows named `…16 bit transparency compares both sample bytes` (3 rows) get `"pixels": [1,1,1,255, 128,128,128,255, 19,19,19,0, 19,19,19,255]` (same as pngjs). No other fixture row changes.

The Rust oracles in `PX/📷️png/📥️decode/🧪️tests/🦀️.rs` and `PX/🖼️image/📥️decode/🧪️tests/🦀️.rs` use `Transformations::STRIP_16`, which truncates. Remove it (keep `EXPAND`), and map the 16-bit output before the RGBA match:

```rust
if info.bit_depth==png::BitDepth::Sixteen{let reduced:Vec<u8>=bytes[..info.buffer_size()].chunks_exact(2).map(|pair|((u32::from(u16::from_be_bytes([pair[0],pair[1]]))+128)/257) as u8).collect();bytes=reduced;}
```

and iterate `bytes[..]` up to `width*height*samples` instead of `info.buffer_size()` (make `bytes` `mut`).

Mount the new test in `PX/📷️png/🦀️.rs`:

```rust
#[cfg(test)]
#[path = "📥️decode/🧪️tests/🔬️deep/🦀️.rs"]
mod deep_sample_tests;
```

### 3. TIFF 16 bit (`PX/🗂️tiff/📥️decode/🦀️.rs`)

- Beside `mod stream;`: `#[path="🎚️deep/🦀️.rs"]\nmod deep;`
- `DEPTH`: `"Only TIFF with 8 or 16 bits per sample is supported (not 1, 4 or 32 bit). | Nur TIFF mit 8 oder 16 Bit je Kanal wird unterstützt (nicht 1, 4 oder 32 Bit)."`
- Struct: add `deep:bool,previous_deep:[u16;4],`; in `new`: `deep:false,previous_deep:[0;4],`.
- `layout`: replace the `bits` loop with

```rust
  self.deep=self.value(bits,0)?==16;
  let depth=if self.deep{16}else{8};
  for index in 0..(bits.count as usize).min(8){if self.value(bits,index)?!=depth{return Err(DEPTH)}}
```

  and after `self.photometric` is read: `if self.deep&&self.photometric==3{return Err(DEPTH)}`.
- `row_bytes`: `self.segment_width*self.samples*if self.deep{2}else{1}`
- `emit`: delete the three lines from `self.x=0;self.row.clear();…` to the end and write `self.end_row();` (defined in `deep`; `end_row` recomputes `y0`).
- `step`: `"emit"=>{if self.deep{self.emit_deep();}else{self.emit();}Ok(())}`

Related:
- Ingress `UNSUPPORTED_REFUSAL_CODES`: `("Only TIFF with 8 bits", …)` becomes `("Only TIFF with 8 or 16 bits","raster.import.tiff-depth")`.
- Fault notice `raster.import.tiff-depth`: the two sentences of `DEPTH`.
- TIFF `🧫️fixtures/🔣️.json` and its TS test: a `refused` row that expects 16 bit to be refused, or the old sentence, must be updated (check).

### 4. Ingress (`X/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs`)

- After `pub mod image_storage;`: `#[path = "🎨️colour/🦀️.rs"]\nmod colour;`
- `PngIngress`: add field `colour:colour::ColourStage,`.
- `ready`: `pub fn ready(&self)->bool{self.phase==5&&!self.colour.pending()}`
- `step`: replace `if self.phase==5{return Ok(true)}` with

```rust
  if self.phase==5{return if self.colour.pending(){self.convert_colour(cx)}else{Ok(true)}}
  if self.job.is_none()&&!self.foreign(){if let Some(source)=bytes.as_deref(){self.inspect_profile(source)?;}}
```

- `RasterCandidateBuilder::step`: `if png.phase!=5{return Ok(false)}` becomes `if !png.ready(){return Ok(false)}`.
- Candidate snapshot: `bit_depth:properties.bit_depth` becomes `bit_depth:8` (update expectations that name another depth).
- `UNSUPPORTED_REFUSAL_CODES`: length 17 to 19, add `("This kind of colour profile","raster.import.profile-unsupported"),("The colour profile in this image","raster.import.profile-damaged")`.

### 5. Blocking import (`X/🚪️io/🧩️composite-and-media/🦀️.rs`, `raster_image_layer_and_asset`)

```rust
    let mut image = semio_image_from_png_bytes(&bytes)?;
    if let Some(transform) = semio_framework_pixels_colour::transform_for(&bytes).map_err(|refusal| refusal.message().to_string())? {
        for frame in &mut image.frames { transform.apply(&mut frame.rgba8); }
    }
    image.bit_depth = 8;
    image.icc = None;
```

Check whether the clipboard or `image:in` routes call `semio_image_from_png_bytes` directly on user files; if so they need the same lines. Stored assets must not be converted again.

### 6. Export work (`X/✏️editor/📤️export/🧵️work/🦀️.rs`)

- Imports: `use semio_framework_pixels_export_scale::{ScaleRequest,ScaledBands};` and `#[path="📏️scale/🦀️.rs"]\nmod scale;`
- `struct ExportData{pending:Vec<u8>,page:Option<Vec<u8>>,held:Vec<u8>,scaled:Vec<u8>}`; in `Default`: `held:Vec::new(),scaled:Vec::new()`.
- `ImageExportWork`: add `request:ScaleRequest,scale:Option<ScaledBands>,`; in `Default`: `request:Default::default(),scale:None,`.
- Constant: `const SCALE_UNITS:u64=4096;`
- `stage`: add the arm `8|9=>"scale",` after `0|1=>"prepare",`.
- `demands`: add `8 => Ok(RetirementDemand { capacity_bytes: self.scale_buffer_bytes(), ..item }),` and `9 => Ok(RetirementDemand { copy_bytes: ENCODE_BLOCK_BYTES, ..item }),`.
- Phase 2: replace `self.phase = 3;` with

```rust
            if self.encoder.is_none() && self.scale.is_none() && self.plan_scale()? { self.phase = 8; } else { self.phase = if self.scale.is_some() { 9 } else { 3 }; }
```

- Phase 3: take the rows from the scaler when there is one:

```rust
            let composite = self.composite.as_mut().unwrap();
            let data = self.data.as_mut().unwrap();
            let (pending, scaled) = (&mut data.pending, &data.scaled);
            let count = {
                let band = match self.scale.as_ref() {
                    Some(scale) => { let (width, height) = scale.destination(); Some((width, height, scale.rows().0, &scaled[..])) }
                    None => composite.band(),
                };
                let Some((width, height, first, rows)) = band else { return Err(fault("raster.export-phase").into()); };
                // unchanged: size check, encoder birth, encode
            };
            super::pay_export_work(effect, count.div_ceil(4).max(1) as u128)?;
            if count == 0 {
                if let Some(scale) = self.scale.as_mut() { scale.next_band(); self.phase = 9; } else { composite.next_band(); self.phase = 2; }
            } else {
                // unchanged
            }
```

(The `// unchanged` lines are instructions, not comments to paste.)

- New arms:

```rust
        8 => {
            super::pay_export_work(effect, 1)?;
            if effect.actual().is_some() { return Err(fault("raster.export-allocation-marker-occupied").into()); }
            *effect.actual() = Some(0);
            let bytes = self.reserve_scale()?;
            *effect.actual() = Some(bytes);
            progress.retained_capacity_bytes = bytes;
            self.phase = 9;
        }
        9 => {
            let units = remaining.min(SCALE_UNITS);
            super::pay_export_work(effect, u128::from(units))?;
            self.scale_turn(units as usize)?;
        }
```

- `cancel`: add `if let Some(scale)=self.scale.as_mut(){scale.cancel()}`.

### 7. Export command, labels, schema

`X/✏️editor/📤️export/🦀️.rs`, in `build_download_job`:

```rust
    macro_rules! size{($command:ident)=>{semio_framework_pixels_export_scale::ScaleRequest{percent:$command.percent,width:$command.width,height:$command.height,pixelated:$command.pixelated==Some(true)}}}
    let(format,request)=match &*original.command{
        RasterCommand::ExportPng(c) if original.tool_id=="exportPng"=>(ImageExportFormat::Png,size!(c)),
        RasterCommand::ExportJpeg(c) if original.tool_id=="exportJpeg"=>{let(quality,background)=c.settings().map_err(|code|semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvalidValue,code))?;(ImageExportFormat::Jpeg{quality,background},size!(c))}
        RasterCommand::ExportBmp(c) if original.tool_id=="exportBmp"=>(ImageExportFormat::Bmp,size!(c)),
        RasterCommand::ExportTiff(c) if original.tool_id=="exportTiff"=>(ImageExportFormat::Tiff,size!(c)),
        RasterCommand::ExportGif(c) if original.tool_id=="exportGif"=>(ImageExportFormat::Gif,size!(c)),
        RasterCommand::ExportWebp(c) if original.tool_id=="exportWebp"=>(ImageExportFormat::Webp,size!(c)),
        _=>return Err(mismatch().into()),
    };
```

and `work:ImageExportWork::scaled(format,request)` in the job literal.

Command structs (`📤️export-png`, `📤️export-jpeg`, the four in `📤️export-formats`): derive `Default` too and add the fields

```rust
pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>
```

Their `🧬️schema/🔣️.json`: copy `properties` and `not` from `PX/📤️export/📏️scale/🧬️schema/🔣️.json` (fix the "none" description of export-formats).

Tests constructing these: `ExportPng {}` etc. becomes `ExportPng::default()` (wire laws, export tests); the `ExportJpeg {…}` literal gets `..Default::default()`.

App assembly (`X/✏️editor/🔌️app-assembly/🦀️.rs`), the visible control:

```rust
fn export_size_args() -> Vec<ActionArgDef> {
    vec![
        ActionArgDef::with_schema("percent", LocalizedLabel::native("Scale (%)", "Skalierung (%)"), ArgSchema::number(Some(1.0), Some(1600.0), Some(1.0), true)),
        ActionArgDef::with_schema("width", LocalizedLabel::native("Width (pixels)", "Breite (Pixel)"), ArgSchema::number(Some(1.0), Some(16384.0), Some(1.0), true)),
        ActionArgDef::with_schema("height", LocalizedLabel::native("Height (pixels)", "Höhe (Pixel)"), ArgSchema::number(Some(1.0), Some(16384.0), Some(1.0), true)),
        ActionArgDef::toggle("pixelated", LocalizedLabel::native("Keep hard pixel edges", "Harte Pixelkanten behalten")),
    ]
}
```

- `.command_args("exportPng", export_size_args())`
- `exportJpeg`: `vec![quality, background].into_iter().chain(export_size_args()).collect()`
- the `EXPORT_FORMAT_COMMANDS` fold: add `.command_args(*id, export_size_args())`.
- Append to the six `action_describe` texts: ` Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.` / ` Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten.`

Check in both hosts that the argument form really opens from the menu; that is what makes the control visible. Not verified.

`PX/📤️export/🦀️.rs`, `stage_labels`: `"scale"=>("Scaling image","Bild wird skaliert"),`.
`X/✏️editor/📤️export/🧬️schema/🔣️.json`: add `"scale"` to the `stage` enum.

Fault notices (`X/🧬️schema/📢️fault-notices/🦀️.rs`):

```rust
("raster.export.scale-invalid", LocalizedLabel::native("Give either a percentage from 1 to 1600, or a width and/or height from 1 to 16384 pixels.", "Entweder einen Prozentwert von 1 bis 1600 oder eine Breite und/oder Höhe von 1 bis 16384 Pixeln angeben.")),
("raster.export.scale-too-large", LocalizedLabel::native("The scaled image would be too large. Keep each side within 16384 pixels and the area within 67,108,864 pixels.", "Das skalierte Bild wäre zu groß. Jede Seite höchstens 16384 Pixel und die Fläche höchstens 67.108.864 Pixel.")),
("raster.export.scale-too-small", LocalizedLabel::native("The image can be made at most 64 times smaller per side. Choose a larger size.", "Das Bild kann je Seite höchstens auf ein 64stel verkleinert werden. Eine größere Größe wählen.")),
("raster.import.profile-unsupported", LocalizedLabel::native("This kind of colour profile is not supported (only RGB matrix and grey profiles). Convert the image to sRGB and import it again.", "Diese Art von Farbprofil wird nicht unterstützt (nur RGB-Matrix- und Graustufenprofile). Wandle das Bild in sRGB um und importiere es erneut.")),
("raster.import.profile-damaged", LocalizedLabel::native("The colour profile in this image is damaged. Save the image without a profile or as sRGB and import it again.", "Das Farbprofil in diesem Bild ist beschädigt. Speichere das Bild ohne Profil oder als sRGB und importiere es erneut.")),
```

Then re-run describe (`🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` lists command arguments).

## To compile and run after the edits

1. `semio-framework-pixels-export-scale`, `semio-framework-pixels-colour` (tests), `semio-framework-pixels-tiff`, `-png`, `-image`, `-export`.
2. Raster import ingress (tests, incl. `colour::tests`), io, editor commands-2, editor commands, editor, fault notices; stdio PNG.
3. Bun: the two new TS tests, PNG decode, image decode, TIFF, export, fault notices.

## Untested and risks

- All Rust is unchecked. Likely spots: visibility from the three child modules, `?` conversions in `📏️scale` and `🎨️colour`.
- `ResizeJob` and `ScaledBands::cropped` allocate outside the export's allocation ledger; an allocator-receipt test on scaled export may object.
- Profile inflation and parsing run in one turn (at most 4 MiB). Pixel conversion and resampling are chunked and cancellable; a single resample step costs at least one destination row.
- The held source rows reach about 60 MiB at 16384 wide and 64x reduction, close to the 64 MiB turn capacity.
- No editor-level test for a scaled export yet (the existing export tests are being compiled in this round); add one per format with `percent: 50` once mounted, and run the browser check: export with width, progress shows "Scaling image", cancel.
- BMP, TIFF and WebP stay uncompressed, so upscaling hits `raster.export.too-large` at about 6.2 megapixels.
