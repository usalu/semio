//! 🗜️ gismap → KMZ — the KML file as `doc.kml` of one deflated archive.
//!
//! @see <https://developers.google.com/kml/documentation/kmzarchives>
use crate::standards::v1::subsets::any::io::exchange::{archive, kml_out};
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    archive::packed("gismap→kmz", &[("doc.kml".to_string(), kml_out::serialize_bytes(snapshot)?)])
}
