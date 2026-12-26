import sys,re;sys.path.insert(0,"/private/tmp/claude-501/s/410251243752/scratchpad")
from edit import edit
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌱️initialization/🦀️.rs"
ids=",".join(f"NativeRecord::RECORD.fields[{i}].id" for i in range(10))
s=open(E).read()
start=s.index("const IDS:[u16;8]="); end=s.index("struct InitialRecord;")
s=s[:start]+f"const IDS:[u16;10]=[{ids}];\nstatic INITIAL_CANVAS:RasterCanvas=RasterCanvas{{x:-256.0,y:-256.0,width:512,height:512}};\n"+s[end:]
open(E,"w").write(s)
edit(E,
 ("RASTER_DOCUMENT_SCHEMA,RASTER_DIALECT};","RasterCanvas,RASTER_DOCUMENT_SCHEMA,RASTER_DIALECT};"),
 ('[2]=>FieldProjectionView::Text("Untitled"),[3..=7]=>FieldProjectionView::List(0),','[2]=>FieldProjectionView::Text("Untitled"),[3]=>FieldProjectionView::Block,[3,0,rest@..]=>semio_framework_dsl_record::DslField::projection_view(&INITIAL_CANVAS,rest)?,[4..=9]=>FieldProjectionView::List(0),'),
 ('!state.layers.is_empty()','state.canvas!=INITIAL_CANVAS||!state.guides.is_empty()||!state.layers.is_empty()'))
