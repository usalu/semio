import pathlib
R=pathlib.Path("/Users/ueli/Documents/semio")
def edit(p,pairs):
    s=p.read_text()
    for a,b in pairs:
        assert a in s,(str(p),a); s=s.replace(a,b,1)
    return (p,s)
done=[]
P=R/"🧰️framework/🔨️modules/🔲️pixels"
done.append(edit(P/"🗜️deflate/🦀️.rs",[("//#region Adler32\n",'#[path = "🌊️stream/🦀️.rs"]\nmod stream;\npub(super) use stream::ZlibStream;\n\n//#region Adler32\n')]))
done.append(edit(P/"🦀️.rs",[("//#region PngCodec\n",'#[path = "🌊️png-stream/🦀️.rs"]\nmod png_stream;\npub use png_stream::PngStream;\n\n//#region PngCodec\n')]))
D=R/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"
done.append(edit(D,[
 ("struct Canvas {\n    width: usize,\n    height: usize,\n","struct Canvas {\n    width: usize,\n    height: usize,\n    top: usize,\n"),
 ("Self { width, height, premultiplied:","Self { width, height, top: 0, premultiplied:"),
 ("let first_row = top[1].max(0.0).floor() as usize;","let first_row = (top[1].max(0.0).floor() as usize).max(self.top);"),
 ("let last_row = (bottom[1].ceil().max(0.0) as usize).min(self.height);","let last_row = (bottom[1].ceil().max(0.0) as usize).min(self.top + self.height);"),
 ("let line = row * stride;\n            let touched = [row, row,","let local = row - self.top;\n            let line = local * stride;\n            let touched = [local, local,"),
 ("[r0.min(row), r1.max(row),","[r0.min(local), r1.max(local),"),
 ("transform_point(inverse, [column as f64 + 0.5, row as f64 + 0.5]);","transform_point(inverse, [column as f64 + 0.5, (row + self.top) as f64 + 0.5]);"),
 ("//#region 🔖️Raster\n",'#[path = "🪟️bands/🦀️.rs"]\nmod bands;\npub use bands::{drawing_raster_size, rasterize_band};\n\n//#region 🔖️Raster\n'),
]))
N=R/"✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any"
done.append(edit(N/"🚪️io/🖌️render/📷️png/🦀️.rs",[
 ("struct Prepare<'a> {",'#[path = "🌊️resumable/🦀️.rs"]\npub mod resumable;\n\nstruct Prepare<\'a> {'),
 ("let mut prepare = Prepare { styles: &drawing.styles, losses: Vec::new(), done: 0, total };",'''let mut prepare = Prepare { styles: &drawing.styles, losses: Vec::new(), done: 0, total };
    let limit = semio_s_artifact_stdio_semio_drawing_png_export::DRAWING_RASTER_MAX_EDGE;
    if drawing.canvas.width.max(drawing.canvas.height) > limit {
        prepare.losses.push(NoteExportLoss { code: "note.export.png.scaled", block: String::new(), detail: format!("{limit}") });
    }'''),
]))
done.append(edit(N/"🚪️io/🖌️render/📖️pdf/🦀️.rs",[("struct Painter<'a> {",'#[path = "🌊️resumable/🦀️.rs"]\npub mod resumable;\n\nstruct Painter<\'a> {')]))
done.append(edit(N/"✏️editor/🎮️commands/💾️save-download/🦀️.rs",[("/// 📤️ One downloadable format.",'#[path = "🧵️work/🦀️.rs"]\npub mod work;\n\n/// 📤️ One downloadable format.')]))
done.append(edit(N/"✏️editor/🧵️retained/🦀️.rs",[
 ("fn selected_block_ids(interaction","pub(crate) fn selected_block_ids(interaction"),
 ('let work = NoteCommandWork::new(tool_id, &request.command, &request.snapshot, &request.interaction_state, &operation).map_err(|fault| semio_plugin::__value::ValueError::new(semio_plugin::__value::ValueRefusalKind::InvalidValue, fault.message.to_string()))?;',
  'use crate::editor::note::commands::save_download::work::NoteExportWork;\n        let work: Box<dyn ArtifactCommandWork<EditorApp<NotePlayApp>>> = if NoteExportWork::renders(&request.command) {\n            Box::new(NoteExportWork::new(tool_id))\n        } else {\n            Box::new(NoteCommandWork::new(tool_id, &request.command, &request.snapshot, &request.interaction_state, &operation).map_err(|fault| semio_plugin::__value::ValueError::new(semio_plugin::__value::ValueRefusalKind::InvalidValue, fault.message.to_string()))?)\n        };'),
]))
for p,s in done: p.write_text(s)
print("connected",len(done))
