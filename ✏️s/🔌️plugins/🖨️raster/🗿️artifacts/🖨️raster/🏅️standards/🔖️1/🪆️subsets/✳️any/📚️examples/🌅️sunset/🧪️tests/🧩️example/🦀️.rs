use semio_s_artifact_raster_raster_examples::{art_raster_sunset, raster_example_document};
use semio_s_artifact_raster_raster_model::io::text::snapshot::print_dsl;
use semio_s_artifact_raster_raster_model::{layer_node_id, retire_raster_value_cold, RasterLayerNode};

/// ⚖️ The committed carrier parses into the advertised layers and is the printer's own text.
#[test]
fn the_sunset_carrier_parses_and_reprints_itself() {
    let document = raster_example_document(art_raster_sunset::ID).expect("the sunset example resolves").expect("the sunset carrier parses");
    assert_eq!(document.layers.iter().map(layer_node_id).collect::<Vec<_>>(), ["sky", "sun", "hills", "glow", "warmth", "card", "title"]);
    let RasterLayerNode::Group { children, .. } = &document.layers[2] else { panic!("the hills are one group") };
    assert_eq!(children.len(), 2);
    assert_eq!((document.canvas.width, document.canvas.height), (1200, 800));
    assert_eq!(print_dsl(&document), art_raster_sunset::PRIMARY_TEXT);
    retire_raster_value_cold(document).expect("the example retires");
}
