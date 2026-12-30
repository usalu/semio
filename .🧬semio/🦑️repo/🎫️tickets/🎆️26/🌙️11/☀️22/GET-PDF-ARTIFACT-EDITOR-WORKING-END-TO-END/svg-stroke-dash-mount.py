from pathlib import Path
import json,re
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs")
s=p.read_text();helper=(root/'svg-stroke-dash-proposal.rs').read_text()
anchor='/// 🫥️ The visible words of page index as selectable SVG text, admitted before their encoded bytes are appended.'
assert s.count(anchor)==1 and 'fn svg_stroke_dash(' not in s
s=s.replace(anchor,helper+'\n'+anchor)
old='            paint.push_str(&format!(" stroke-dasharray=\\"{}\\" stroke-dashoffset=\\"{}\\"", dash.iter().map(|value| number(value).to_string()).collect::<Vec<_>>().join(" "), number(&stroke["dashOffset"])));'
line=next(x for x in s.splitlines() if 'paint.push_str(&format!(" stroke-dasharray=' in x);assert 'collect::<Vec<_>>().join(" ")' in line
s=s.replace(line,'            paint.push_str(&svg_stroke_dash(dash, &stroke["dashOffset"], maximum)?);')
anchor='    #[test]\n    fn short_svg_clip_rectangle_refuses_without_changing_clip_state() {'
assert s.count(anchor)==1
regression=r"""    #[test]
    fn svg_stroke_dash_is_bounded_and_preserves_layer_paint_and_clips() {
        let values = [json!(1), json!(2.5), Value::Null];
        let offset = json!(-0.25);
        let expected = " stroke-dasharray=\"1 2.5 0\" stroke-dashoffset=\"-0.25\"";
        assert_eq!(svg_stroke_dash(&values, &offset, expected.len()).unwrap(), expected);
        let failure = svg_stroke_dash(&values, &offset, expected.len() - 1).unwrap_err();
        assert_eq!(failure.code.as_str(), PdfFault::SvgExportLimit.code());

        let mut layer = json!({
            "segments": [{"kind":"move","to":[0,0]}, {"kind":"line","to":[10,10]}],
            "stroke": {"color":[1,0,0,1],"width":2.5}
        });
        let mut definitions = String::new();
        let mut next = 0;
        let plain = svg_layer(&layer, &mut definitions, &mut next, 1024).unwrap();
        assert_eq!(plain, "<path d=\"M0 0L10 10\" fill-rule=\"evenodd\" fill=\"none\" stroke=\"#ff0000\" stroke-opacity=\"1\" stroke-width=\"2.5\"/>");
        assert!(definitions.is_empty());
        assert_eq!(next, 0);
        layer["clipRect"] = json!([0, 0, 10, 10]);
        let clipped = svg_layer(&layer, &mut definitions, &mut next, 1024).unwrap();
        assert_eq!(clipped, format!("<g clip-path=\"url(#c1)\">{plain}</g>"));
        assert_eq!(definitions, "<clipPath id=\"c1\"><rect x=\"0\" y=\"0\" width=\"10\" height=\"10\"/></clipPath>");
        layer["stroke"]["dash"] = json!([1, 2.5, null]);
        layer["stroke"]["dashOffset"] = json!(-0.25);
        layer["clipRect"] = Value::Null;
        definitions.clear();
        let dashed = svg_layer(&layer, &mut definitions, &mut next, 1024).unwrap();
        assert_eq!(dashed, plain.replace("/>", &format!("{expected}/>")));
        assert!(definitions.is_empty());
        assert_eq!(next, 1);
    }

"""
s=s.replace(anchor,regression+anchor)
run=Path('/Users/ueli/Library/Caches/semio/state/3f08bbea/f/runs/20261228T144345517Z-70035-c8u05t')
state=json.loads((run/'run.json').read_text());assert state['state']=='running',state
logs=[root/'🗑️generated'/'rel46-run.log',run/'output.log']
for path in logs:
 data=path.read_text();assert not re.search(r'(?m)^\s*(Checking|Compiling|Finished)\s',data),('compiler started',path)
print('Rel46 running; no compiler markers in both exact logs; writing source')
p.write_text(s)
