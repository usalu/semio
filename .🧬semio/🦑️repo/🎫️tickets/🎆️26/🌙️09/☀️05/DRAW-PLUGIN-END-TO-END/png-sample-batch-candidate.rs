/// 🧮️ Caps an existing sample-page batch to caller items, fuel and the interaction slice.
fn sample_batch_items(slots:usize,items:usize,fuel:u64)->usize {
    slots.min(items).min(usize::try_from(fuel).unwrap_or(usize::MAX)).min(64)
}
