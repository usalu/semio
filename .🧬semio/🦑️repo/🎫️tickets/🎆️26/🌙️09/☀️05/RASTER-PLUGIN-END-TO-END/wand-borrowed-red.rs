use std::sync::Arc;

#[derive(semio_framework_value::RetireOwned)]
pub struct Frame(pub Vec<u8>, pub [u32; 2]);

impl crate::candidate::FrameReader for Frame {
    fn dimensions(&self) -> [u32; 2] { self.1 }
    fn pixels(&self) -> &[u8] { &self.0 }
}

/// 🧪️ The candidate owns only an identity lease and flood state; each turn resolves its pixels from that same immutable owner.
pub trait BorrowedWandCandidate {
    type Failure;
    fn new(source: &Arc<Frame>, width: u32, height: u32, seed: [u32; 2], tolerance: u8) -> Result<Self, Self::Failure> where Self: Sized;
    fn advance(&mut self, source: &Arc<Frame>, budget: usize, selection: Option<&[u8]>) -> Result<bool, Self::Failure>;
    fn result(&self) -> Result<&[u8], Self::Failure>;
    fn last_work_units(&self) -> usize;
    fn last_copy_bytes(&self) -> usize;
    fn cancel_and_retire(&mut self, work: usize, release: usize) -> Result<bool, Self::Failure>;
}

pub fn contract<C: BorrowedWandCandidate>() where C::Failure: std::fmt::Debug {
    let rows: serde_json::Value = serde_json::from_str(crate::FIXTURE).unwrap();
    for row in rows["floodSelections"].as_array().unwrap() {
        let pixels: Vec<u8> = serde_json::from_value(row["image"]["pixels"].clone()).unwrap();
        let dimensions = [row["image"]["width"].as_u64().unwrap() as u32, row["image"]["height"].as_u64().unwrap() as u32];
        let source = Arc::new(Frame(pixels, dimensions));
        let equal_but_foreign = Arc::new(Frame(source.0.clone(), dimensions));
        let expected: Vec<u8> = serde_json::from_value(row["expected"].clone()).unwrap();
        let selection: Option<Vec<u8>> = row.get("selection").map(|value| serde_json::from_value(value.clone()).unwrap());
        for budget in [1, 2, 32] {
            let mut work = C::new(&source, row["image"]["width"].as_u64().unwrap() as u32, row["image"]["height"].as_u64().unwrap() as u32,
                [row["seed"][0].as_u64().unwrap() as u32, row["seed"][1].as_u64().unwrap() as u32], row["tolerance"].as_u64().unwrap() as u8).unwrap();
            assert!(work.advance(&equal_but_foreign, budget, selection.as_deref()).is_err());
            let mut done = false;
            for _ in 0..10000 {
                done = work.advance(&source, budget, selection.as_deref()).unwrap();
                assert!(work.last_work_units() <= budget);
                assert!(work.last_copy_bytes() <= budget * 21 + 3 * std::mem::size_of::<usize>());
                if done { break; }
            }
            assert!(done);
            assert_eq!(work.result().unwrap(), expected);
            let mut closed = false;
            for _ in 0..10000 { if work.cancel_and_retire(254, 1_048_576).unwrap() { closed = true; break; } }
            assert!(closed);
            assert_eq!(Arc::strong_count(&source), 1);
        }
        let mut partial = C::new(&source, row["image"]["width"].as_u64().unwrap() as u32, row["image"]["height"].as_u64().unwrap() as u32,
            [row["seed"][0].as_u64().unwrap() as u32, row["seed"][1].as_u64().unwrap() as u32], row["tolerance"].as_u64().unwrap() as u8).unwrap();
        partial.advance(&source, 1, selection.as_deref()).unwrap();
        let mut closed = false;
        for _ in 0..10000 { if partial.cancel_and_retire(254, 1_048_576).unwrap() { closed = true; break; } }
        assert!(closed);
        assert_eq!(Arc::strong_count(&source), 1);
    }
}
