#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/part-kind.rs"] mod part_kind;
#[test] fn explicit_binary_type_beats_xml_suffix() { assert!(!part_kind::xlsx_part_is_xml("application/octet-stream")); }
#[test] fn known_xml_and_vml_media_types_remain_xml() { assert!(part_kind::xlsx_part_is_xml("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml")); assert!(part_kind::xlsx_part_is_xml("application/vnd.openxmlformats-officedocument.vmlDrawing")); }
