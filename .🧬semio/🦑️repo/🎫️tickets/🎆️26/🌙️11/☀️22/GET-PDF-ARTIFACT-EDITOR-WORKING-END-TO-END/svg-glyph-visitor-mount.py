from pathlib import Path
import re,json
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page")
picture=p/'🖼️page-picture/🦀️.rs';export=p/'📤️export/🦀️.rs';source=picture.read_text();svg=export.read_text()
old='use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::truetype::{TrueTypeFont, TrueTypeOutlineSegment};'
new='use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::truetype::TrueTypeFont;\npub use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::truetype::TrueTypeOutlineSegment;'
assert source.count(old)==1;source=source.replace(old,new)
a=source.index('pub fn glyph_segments(');b=source.index('/// 🏋️ The most pixels',a);original=source[a:b];assert original==(root/'🗑️generated/svg-glyph-original-fragment.rs').read_text();source=source[:a]+(root/'svg-glyph-visitor-candidate.rs').read_text()+'\n'+source[b:]
anchor='/// 🖌️ One canvas layer as SVG, its gradient and clips declared in `definitions`.';assert svg.count(anchor)==1;svg=svg.replace(anchor,(root/'svg-glyph-writer-candidate.rs').read_text()+'\n'+anchor)
old='path_data(&Value::Array(glyph_segments(layer)), maximum)?';assert svg.count(old)==1;svg=svg.replace(old,'svg_glyph_path(layer, maximum)?')
anchor='    #[test]\n    fn svg_stroke_dash_is_bounded_and_preserves_layer_paint_and_clips() {';assert svg.count(anchor)==1
regression=r"""    #[test]
    fn svg_glyph_path_preserves_outline_and_refuses_one_short() {
        let layer = json!({"text":{"content":"Agé","fontFamily":"Anta","size":20.0},"x":2.0,"y":10.0,"width":100.0,"height":20.0});
        let path = svg_glyph_path(&layer, 100_000).unwrap();
        assert!(path.starts_with('M'));
        assert!(path.contains('Z'));
        assert_eq!(svg_glyph_path(&layer, path.len()).unwrap(), path);
        assert_eq!(svg_glyph_path(&layer, path.len() - 1).unwrap_err().code.as_str(), PdfFault::SvgExportLimit.code());
        let mut definitions = String::new();
        let mut next = 0;
        let output = svg_layer(&layer, &mut definitions, &mut next, 100_000).unwrap();
        assert!(output.contains("fill-rule=\"nonzero\""));
        assert!(output.contains(&format!("d=\"{path}\"")));
    }

"""
svg=svg.replace(anchor,regression+anchor)
logs=['rel46-run.log','rel47-run.log','native-page-panels-post-scope.log'];compiled=re.compile(r'(?m)^\s*(?:Checking|Compiling|Finished)\s+')
for name in logs:
 data=(root/'🗑️generated'/name).read_text(errors='replace');assert not compiled.search(data),('compiler started',name)
for ident in ['20261228T173615833Z-74186-t7hpr2','20261228T140811096Z-9267-f1uw70']:
 run=Path('/Users/ueli/Library/Caches/semio/state/3f08bbea/f/runs')/ident
 status=json.loads((run/'run.json').read_text());assert status['state']=='running',(ident,status)
 assert not compiled.search((run/'output.log').read_text(errors='replace')),('compiler started',ident)
print('Rel46/Rel47/native logs clear; Rel47/native managers running; mounting exact visitor and SVG writer')
picture.write_text(source);export.write_text(svg)
