import pathlib
def sub(path, old, new, count=1):
    p=pathlib.Path(path); s=p.read_text(encoding='utf-8')
    assert s.count(old)==count, (path, old[:60], s.count(old))
    p.write_text(s.replace(old,new), encoding='utf-8')

p=pathlib.Path('🧬️schema/🎯️selection/📦️coverage/🦀️.rs'); s=p.read_text(encoding='utf-8')
a=s.index('impl Clone for RasterSelectionSpans {'); b=s.index('impl RasterSelectionSpans{\n    pub fn page_count')
body=s[a:b]
s=s[:a]+'''impl Clone for RasterSelectionSpans {
    fn clone(&self) -> Self {
        Self::from_rows(self.iter().copied()).expect("Raster coverage clone rows were already admitted")
    }
}
'''+s[b:]
head=body[body.index('        use semio_framework_pixels'):body.index('        let mut turns = BlockingTurns::new')]
loop=body[body.index('        let mut turns = BlockingTurns::new'):body.rindex('        output\n    }\n}')]
loop=loop.replace('RasterSelectionSpansBuilder::new(self.len).expect("Raster coverage clone length is admitted")','RasterSelectionSpansBuilder::new(len)?')
loop=loop.replace('let (mut rows, mut row, mut accepted) = (self.iter().copied(), None, 0usize);','let (mut row, mut accepted) = (None, 0usize);')
loop=loop.replace('break turn(&mut turns, |effect| builder.take(effect)).expect("Raster coverage clone takes").expect("Raster coverage clone output is funded");','break Ok(turn(&mut turns, |effect| builder.take(effect)).expect("Raster coverage takes").expect("Raster coverage output is funded"));')
loop=loop.replace('turn(&mut turns, |effect| builder.push(&mut row, effect)).expect("Raster coverage clone pushes");\n','if let Err(error) = turn(&mut turns, |effect| builder.push(&mut row, effect)) {\n                    break Err(error);\n                }\n')
loop=loop.replace('accepted == self.len','accepted == len').replace('Raster coverage clone','Raster coverage')
new='''    /// 🧊️ Packs sorted, disjoint `rows` into fresh pages through the granted builder, on the calling thread.
    pub fn from_rows(mut rows: impl ExactSizeIterator<Item = RasterSelectionSpan>) -> Result<Self, ValueError> {
'''+head+'        let len = rows.len();\n'+loop+'        output\n    }\n'
s=s.replace('impl RasterSelectionSpans{\n    pub fn page_count','impl RasterSelectionSpans{\n'+new+'    pub fn page_count')
p.write_text(s,encoding='utf-8')

t='✏️editor/🎮️commands/🫳️transform-selection/🦀️.rs'
sub(t,'spans: RasterSelectionSpans::from_value(spans.to_value()).map_err(','spans: RasterSelectionSpans::from_rows(spans.into_iter()).map_err(')
w='✏️editor/🎮️commands/🖊️stroke/🧵️work/🦀️.rs'
sub(w,'let coverage = <RasterSelectionSpans as FromValue>::from_value(<Vec<_> as ToValue>::to_value(&rows)).map_err(|_: ValueError|','let coverage = RasterSelectionSpans::from_rows(rows.into_iter()).map_err(|_|')
g='✏️editor/🎮️commands/📐️geometry/🧪️tests/🦀️.rs'
sub(g,'''    let selection: RasterPixelSelection = decoded(&fixture()["selection"]);
''','''    let row = &fixture()["selection"];
    let number = |value: &Value| value.as_u64().expect("a number") as u32;
    let spans: Vec<RasterSelectionSpan> = row["spans"].as_array().expect("spans").iter().map(|span| RasterSelectionSpan { start: number(&span["start"]), length: number(&span["length"]), coverage: number(&span["coverage"]) }).collect();
    let text = |key: &str| row[key].as_str().expect("a string").to_string();
    let selection = RasterPixelSelection { layer_id: text("layerId"), target: text("target"), width: number(&row["width"]), height: number(&row["height"]), spans: RasterSelectionSpans::from_rows(spans.into_iter()).expect("the rows pack") };
''')
sub(g,'mint_raster_image_child, semio_image_from_rgba8, RasterCanvas, RasterGuide, RasterLayerNode, SemioImageSnapshot}','mint_raster_image_child, semio_image_from_rgba8, RasterCanvas, RasterGuide, RasterLayerNode, RasterSelectionSpan, RasterSelectionSpans, SemioImageSnapshot}')
