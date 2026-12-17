
use std::cell::Cell;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub enum HitKind { Generic }
#[derive(Clone, Copy, Debug)]
pub enum DragAxis { Both }

struct CountingAllocator;
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}
unsafe impl std::alloc::GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| {
            if let Some(total) = count.get() { count.set(Some(total + 1)); }
        });
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
}
fn hit(id: u32) -> HitTarget<u32> {
    HitTarget { rect: Rect::new(0.0,0.0,8.0,8.0), event: Some(id), control_id: Some(id.to_string()),
        kind: HitKind::Generic, drag_axis: Some(DragAxis::Both), drag_data: None }
}
fn visible(registry: &HitRegistry<u32>) -> u32 {
    registry.resolve(2.0,2.0).and_then(|hit| hit.event).unwrap_or_default()
}

#[test]
fn language_neutral_hit_lifecycle() {
    for &(label,steps) in CASES {
        let mut registry = HitRegistry::default();
        let mut witnesses = HashMap::new();
        for &(op,id,expected,winner) in steps {
            let passed = match op {
                "reserve" => {
                    let target = hit(id);
                    let original = target.control_id.as_ref().unwrap().as_ptr();
                    ALLOCATIONS.with(|count| count.set(Some(0)));
                    let result = registry.reserve(target);
                    assert_eq!(ALLOCATIONS.with(|count| count.replace(None)), Some(0));
                    match result {
                        Ok(witness) => {
                            let queued = registry.staging.last().unwrap();
                            assert_eq!(queued.control_id.as_ref().unwrap().as_ptr(),original);
                            assert!(!queued.rect.contains(0.0,0.0));
                            witnesses.insert(id,witness);
                            true
                        }
                        Err(target) => {
                            assert_eq!(target.control_id.as_ref().unwrap().as_ptr(),original);
                            false
                        }
                    }
                }
                "register" => registry.register(hit(id)),
                "activate" => registry.activate(&[Some(witnesses[&id])]),
                "repeat in batch" => registry.activate(&[Some(witnesses[&id]); 2]),
                "retire" => registry.retire_step(),
                "publish" => {
                    let prior = registry.generation;
                    registry.publish() != prior
                }
                _ => panic!("unknown op"),
            };
            assert_eq!(passed, expected, "{label} {op} {id}");
            assert_eq!(visible(&registry), winner, "{label} {op} {id}");
        }
    }
}

#[test]
fn an_invalid_batch_leaves_every_other_reserved_hit_inactive() {
    let mut registry = HitRegistry::default();
    let stale = registry.reserve(hit(2)).unwrap();
    assert!(registry.retire_step());
    let first = registry.reserve(hit(3)).unwrap();
    let second = registry.reserve(hit(4)).unwrap();
    assert!(!registry.activate(&[Some(first), Some(stale)]));
    assert_eq!(registry.reservations.iter().flatten().count(),2);
    assert!(registry.staging.iter().all(|target| !target.rect.contains(0.0,0.0)));
    assert!(registry.activate(&[Some(first),Some(second)]));
    assert_eq!(registry.publish(),1);
    assert_eq!(visible(&registry),4);
}

#[test]
fn capacity_refusal_returns_the_original_owned_hit() {
    let mut registry = HitRegistry::default();
    for index in 0..HIT_TARGET_CAPACITY {
        assert!(registry.register(hit(index as u32)));
    }
    let original = hit(9);
    let allocation = original.control_id.as_ref().unwrap().as_ptr();
    let rejected = registry.reserve(original).unwrap_err();
    assert_eq!(rejected.control_id.as_ref().unwrap().as_ptr(),allocation);
    assert_eq!(registry.staging.len(),HIT_TARGET_CAPACITY);
    assert!(!registry.has_reservations());
}
