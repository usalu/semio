extern crate self as semio_s_artifact_norm_iso16757_checks_common;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_s_plugin_norm_compliance;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckStatus { UnverifiedBasis, Info, Warning }
pub type LocalizedCopy = (String, String);
#[derive(Default)]
pub struct CheckReport(Vec<CheckStatus>);
impl CheckReport { pub fn push(&mut self, value: CheckStatus) { self.0.push(value); } }
pub fn copy(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy { (en.into(),de.into()) }
pub fn q_dim(_value: f64) {}
pub fn subject(_id: impl Into<String>, _path: impl Into<String>, _en: impl Into<String>, _de: impl Into<String>) {}
pub fn assess(_: String, _: &str, _: &str, _: (), _: LocalizedCopy, _: LocalizedCopy, status: CheckStatus, _: (), _: (), _: Vec<()>) -> CheckStatus { status }

pub struct Iso16757Snapshot { catalogue: part_1::Catalogue, geometry: part_2::GeometryCatalogue }
pub mod part_1 {
    #[derive(Clone, Copy)]
    pub enum RecognitionResult { Recognized, NotRecognized }
    pub struct RecognitionAssessment {
        pub result: RecognitionResult, pub assessed_class_id: String, pub assessed_geometry_fingerprint: String,
        pub assessor: String, pub assessed_at: String
    }
    pub struct Type5Evidence { pub geometry_id: String, pub recognition: Option<RecognitionAssessment> }
    pub struct Series { pub id: String, pub class_id: String }
    pub struct Class { pub id: String }
    pub struct Variant { pub id: String, pub type5: Option<Type5Evidence> }
    pub struct Product { pub id: String, pub series_id: String, pub type5: Option<Type5Evidence>, pub variants: Vec<Variant> }
    pub struct Catalogue { pub product_series: Vec<Series>, pub product_classes: Vec<Class>, pub products: Vec<Product> }
    pub fn valid_type5_assessed_at(value: &str) -> bool { value == "2026-12-10T12:00:00Z" }
}
pub mod part_2 {
    pub struct GeometryCatalogue(pub Option<String>);
    pub struct ShapeFingerprintError;
    pub fn shape_fingerprint(geometry: &GeometryCatalogue, _: &str, _: usize, _: impl FnMut(usize) -> bool) -> Result<String, ShapeFingerprintError> {
        geometry.0.clone().ok_or(ShapeFingerprintError)
    }
}
#[path = PATH_TO_REPORT]
mod production;
fn main() {
    use CheckStatus::*;
    use part_1::*;
    let accepted = |result| Some(Type5Evidence {
        geometry_id: "shape".into(),
        recognition: Some(RecognitionAssessment {
            result, assessed_class_id: "class".into(), assessed_geometry_fingerprint: "fresh".into(),
            assessor: "Designer".into(), assessed_at: "2026-12-10T12:00:00Z".into()
        })
    });
    let mut document = Iso16757Snapshot {
        catalogue: Catalogue {
            product_series: vec![Series { id: "series".into(), class_id: "class".into() }],
            product_classes: vec![Class { id: "class".into() }],
            products: vec![Product { id: "product".into(), series_id: "series".into(), type5: accepted(RecognitionResult::Recognized),
                variants: vec![Variant { id: "variant".into(), type5: accepted(RecognitionResult::NotRecognized) }] }]
        },
        geometry: part_2::GeometryCatalogue(Some("fresh".into()))
    };
    let report = |document: &Iso16757Snapshot| {
        let mut report = CheckReport::default();
        production::check_type5_recognition(document, &mut report);
        report.0
    };
    assert_eq!(report(&document), [Info, Warning]);
    document.geometry.0 = Some("changed".into());
    assert_eq!(report(&document), [UnverifiedBasis, UnverifiedBasis]);
    document.catalogue.products[0].variants[0].type5 = None;
    assert_eq!(report(&document), [UnverifiedBasis]);
    document.geometry.0 = Some("fresh".into());
    document.catalogue.product_classes[0].id = "unknown".into();
    assert_eq!(report(&document), [UnverifiedBasis]);
    println!("ISO Type 5 production report checked four evidence scenarios.");
}
