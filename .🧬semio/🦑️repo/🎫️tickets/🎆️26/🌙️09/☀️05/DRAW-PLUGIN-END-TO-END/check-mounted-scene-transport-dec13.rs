
extern crate self as semio_framework_job;
use effects::{SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch};

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize,
    pub maximum_copy_bytes: usize,
    pub maximum_capacity_bytes: usize,
    pub maximum_release_bytes: usize,
    pub maximum_depth: usize,
}

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress {
    pub copied_items: usize,
    pub released_bytes: usize,
}

struct Document {
    key: usize,
    owned: Option<Box<[u8; 8]>>,
}

impl SceneFrameEffects for Document {
    fn next_prepare_demand(&self) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, ..Default::default() }
    }

    fn prepare_step(&mut self, _: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        (Ok(true), RetainedCloneProgress { copied_items: 1, ..Default::default() })
    }

    fn next_close_demand(&self) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: 8, maximum_depth: 1, ..Default::default() }
    }

    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        assert!(grant.maximum_items >= 1 && grant.maximum_release_bytes >= 8);
        assert!(self.owned.take().is_some());
        (true, RetainedCloneProgress { copied_items: 1, released_bytes: 8 })
    }
}

fn document(key: usize, sealed: bool) -> SceneFrameOutput {
    let mut output = SceneFrameOutput::default();
    assert!(output.install(Box::new(Document { key, owned: Some(Box::new([0; 8])) })).is_ok());
    if sealed {
        assert_eq!(output.prepare_step(RetainedCloneGrant::default()).0, Ok(false));
        let (ready, receipt) = output.prepare_step(output.next_prepare_demand());
        assert_eq!(ready, Ok(true));
        assert_eq!(receipt.copied_items, 1);
        assert!(output.seal());
    }
    output
}

#[test]
fn language_neutral_scenarios() {
    for &(name, actions) in SCENARIOS {
        let mut batch = SceneFrameOutputBatch::default();
        let mut keys = Vec::new();
        let mut occupied = 0;
        for &(step, key, expected, remaining) in actions {
            let passed = match step {
                "push" | "unsealed" => {
                    let mut output = document(key, step == "push");
                    let admitted = batch.push_prepared(&mut output);
                    assert_eq!(output.is_empty(), admitted);
                    if admitted {
                        keys.push(key);
                        occupied += 1;
                    } else {
                        while !output.is_empty() { output.close_step(output.next_close_demand()).unwrap(); }
                    }
                    admitted
                }
                "reset" => {
                    batch = std::mem::take(&mut batch);
                    true
                }
                "take" => match batch.take_prepared::<Document>(key) {
                    Some(document) => {
                        assert_eq!(document.key, keys[key]);
                        occupied -= 1;
                        true
                    },
                    None => false,
                }
                "cancel" => batch.close_step(RetainedCloneGrant::default()).is_some(),
                "retire" => {
                    let quote = batch.next_close_demand();
                    let progress = batch.close_step(quote).expect("funded close");
                    assert_eq!(progress.copied_items, 1);
                    assert_eq!(progress.released_bytes, quote.maximum_release_bytes);
                    if quote.maximum_release_bytes == std::mem::size_of::<Document>() { occupied -= 1; }
                    true
                }
                _ => panic!("unknown fixture action"),
            };
            assert_eq!(passed, expected, "{name} {step} {key}");
            assert_eq!(occupied, remaining, "{name} {step} {key}");
            assert_eq!(batch.is_empty(), remaining == 0);
        }
        while !batch.is_empty() { batch.close_step(batch.next_close_demand()).unwrap(); }
    }
}

#[test]
fn wrong_type_retains_the_exact_owner() {
    struct Other;
    impl SceneFrameEffects for Other {
        fn next_close_demand(&self) -> RetainedCloneGrant { Default::default() }
        fn close_step(&mut self, _: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
            (true, Default::default())
        }
    }
    let mut owner = SceneFrameOutputBatch::default();
    assert!(owner.push_prepared(&mut document(9, true)));
    assert!(owner.take_prepared::<Other>(0).is_none());
    assert_eq!(owner.take_prepared::<Document>(0).unwrap().key, 9);
    assert!(owner.is_empty());
}
