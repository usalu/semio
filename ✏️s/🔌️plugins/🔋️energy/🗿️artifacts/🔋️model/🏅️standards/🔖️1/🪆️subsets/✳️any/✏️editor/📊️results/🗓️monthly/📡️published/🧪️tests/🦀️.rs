//! 🧪️ The wire image the oracle writes with `struct` reads back as its monthly figures.
use super::*;

struct Image(Vec<u8>);

impl EnergyResultSource for Image {
    fn complete(&self) -> bool {
        true
    }
    fn byte_len(&self) -> usize {
        self.0.len()
    }
    fn read_fixed<const N: usize>(&self, offset: usize) -> Option<[u8; N]> {
        self.0.get(offset..offset.checked_add(N)?)?.try_into().ok()
    }
}

#[test]
fn a_published_image_answers_the_monthly_differences_and_scales() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let hex = law["imageHex"].as_str().unwrap();
    let image = Image((0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect());
    let results = IndexedEnergyResults::new(image).unwrap();
    let months = PublishedMonths::new(&results).unwrap();
    assert_eq!(months.periods().len(), law["periods"].as_array().unwrap().len());
    for field in 0..4 {
        assert_eq!(months.bounds(field), [0, 1].map(|end| law["bounds"][field][end].as_f64().unwrap()));
    }
    for (face, id) in law["ids"].as_array().unwrap().iter().enumerate() {
        let row = months.row_of(id.as_u64().unwrap() as u32).unwrap();
        for month in 0..months.periods().len() {
            assert_eq!(months.kwh(row, month), Some([0, 1, 2, 3].map(|field| law["monthly"][face][month][field].as_f64().unwrap())));
        }
        assert_eq!(months.kwh(row, months.periods().len()), None);
    }
}
