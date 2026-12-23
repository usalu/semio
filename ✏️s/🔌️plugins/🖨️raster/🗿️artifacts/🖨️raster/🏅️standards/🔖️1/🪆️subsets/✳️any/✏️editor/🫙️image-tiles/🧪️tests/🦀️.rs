use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
use semio_plugin::host::requests::RequestRegistry;
use semio_plugin::host::Host;
use semio_plugin::Effect;
use std::collections::BTreeMap;

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
const TURNS: usize = 4_096;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn image() -> TileImage {
    let law = law();
    let (width, height) = (law["image"]["width"].as_u64().unwrap() as u32, law["image"]["height"].as_u64().unwrap() as u32);
    let mut state = law["image"]["seed"].as_u64().unwrap() as u32;
    let rgba = (0..width * height * 4)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    TileImage { width, height, rgba }
}

/// 🎭️ The host of the law: a content store that answers each drained effect.
fn answer(registry: &RequestRegistry, store: &mut BTreeMap<String, Vec<u8>>) -> usize {
    let mut written = 0;
    for effect in registry.drain() {
        match effect {
            Effect::BlobWrite { req, bytes, .. } => {
                let address = semio_framework_hash::hash(&bytes).to_hex();
                store.insert(address.clone(), bytes);
                registry.resolve(req, Ok(address.into_bytes()));
                written += 1;
            }
            Effect::BlobLoad { req, hash } => registry.resolve(req, store.get(&hash).cloned().ok_or_else(|| semio_plugin::Fault::from("blob is nowhere"))),
            other => panic!("unexpected effect {other:?}"),
        }
    }
    written
}

struct Law {
    registry: RequestRegistry,
    host: Host,
    caller: OriginalJobFixtureCaller,
    store: BTreeMap<String, Vec<u8>>,
}

impl Law {
    fn new(operation: u64) -> Self {
        let registry = RequestRegistry::new();
        let host = Host::new(registry.for_instance(9));
        let caller = OriginalJobFixtureCaller::admit(OperationId(operation), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 1_000_000);
        Self { registry, host, caller, store: BTreeMap::new() }
    }

    fn run(&mut self, direction: TileDirection, stop_after_writes: usize) -> Result<usize, String> {
        let mut job = ImageTileJob::new(direction, vec![image()]);
        let (mut written, mut outcome) = (0, Err("never finished".to_string()));
        for _ in 0..TURNS * 4 {
            if written >= stop_after_writes {
                outcome = Err("cancelled".to_string());
                break;
            }
            match self.caller.turn(GRANT, |cx| job.step(&self.host, cx)) {
                Ok(TileStep::Done(count)) => {
                    outcome = Ok(count);
                    break;
                }
                Ok(_) => written += answer(&self.registry, &mut self.store),
                Err(failure) => {
                    outcome = Err(failure.diagnostic().to_string());
                    break;
                }
            }
        }
        assert!((0..TURNS).any(|_| self.caller.turn(GRANT, |cx| job.close(&self.host, cx)).unwrap()), "the job closes");
        outcome
    }
}

#[test]
fn tiles_written_are_read_back() {
    let mut law = Law::new(911);
    let written = law.run(TileDirection::Store, usize::MAX).unwrap();
    assert_eq!(written, law.store.len());
    assert!(law.run(TileDirection::Load, usize::MAX).unwrap() >= written);
    law.caller.retire(GRANT);
}

#[test]
fn a_cancel_in_the_middle_leaves_the_image_missing_until_stored_again() {
    let mut law = Law::new(912);
    let cancel = self::law()["cancelAfterWrites"].as_u64().unwrap() as usize;
    assert_eq!(law.run(TileDirection::Store, cancel), Err("cancelled".to_string()));
    assert_eq!(law.store.len(), cancel);
    assert!(law.registry.drain().is_empty(), "no effect stays queued");
    assert!(law.run(TileDirection::Load, usize::MAX).is_err());
    law.run(TileDirection::Store, usize::MAX).unwrap();
    law.run(TileDirection::Load, usize::MAX).unwrap();
    law.caller.retire(GRANT);
}

#[test]
fn opening_and_a_remote_edit_each_dispatch_one_load() {
    for step in law()["trigger"].as_array().unwrap() {
        let effect = load_effect(41, [step["revision"].as_u64().unwrap() as u8; 32], step["images"].as_bool().unwrap());
        assert_eq!(effect.is_some(), step["dispatch"].as_bool().unwrap(), "{}", step["cause"]);
    }
}
