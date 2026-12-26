import sys; sys.path.insert(0,'.'); from edit import edit
X="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
b=X+"/🚪️io/💾️binary/🧬️mutations/borrowed.rs"
edit(b,("fn floats<'a>(value: &'a [f64],",'''fn guides<'a>(value: &'a [semio_s_artifact_raster_raster_model::RasterGuide], path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    match path { [] => Ok(FieldProjectionView::List(value.len())), [row, rest @ ..] => DslField::projection_view(value.get(*row).ok_or_else(projection_path_error)?, rest) }
}

fn floats<'a>(value: &'a [f64],'''),
 ("[0, rest @ ..]) => DslField::projection_view(&value.expected, rest),\n            (RasterMutation::ChangeGuides(value), [1, rest @ ..]) => DslField::projection_view(&value.guides, rest),","[0, rest @ ..]) => guides(&value.expected, rest),\n            (RasterMutation::ChangeGuides(value), [1, rest @ ..]) => guides(&value.guides, rest),"),
 ("            (RasterMutation::ChangeGuides(value), [0, rest @ ..]) => DslField::projection_key(&value.expected, rest, index),\n            (RasterMutation::ChangeGuides(value), [1, rest @ ..]) => DslField::projection_key(&value.guides, rest, index),\n",""))
