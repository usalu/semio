use super::*;

#[test]
fn exact_scope_and_fifo_keep_refused_state_unchanged() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧩️order.json")).unwrap();
    let key = semio_os_spr::atomic_group::AtomicBackboneKey { digest: [7; 32], extent: fixture["extent"].as_u64().unwrap() as u32 };
    let mut order = AtomicGroupOrder::default();
    for step in fixture["steps"].as_array().unwrap() {
        let scope = step["scope"].as_str().unwrap();
        let part = AtomicBackbonePart { key, ordinal: step["ordinal"].as_u64().unwrap() as u16 };
        let result = order.check(&scope, part);
        let actual = match result { Ok(()) => "accept", Err(AtomicGroupRefusal::Busy) => "busy", Err(AtomicGroupRefusal::Invalid) => "invalid" };
        assert_eq!(actual, step["expect"].as_str().unwrap());
        if result.is_ok() { order.commit(scope, part).unwrap(); }
    }
    assert!(!order.release(&"B", key));
    assert!(order.release(&"A", key));
    assert!(order.check(&"B", AtomicBackbonePart { key, ordinal: 0 }).is_ok());
}

#[test]
fn only_the_exact_owner_can_release_or_abort() {
    let key = semio_os_spr::atomic_group::AtomicBackboneKey { digest: [3; 32], extent: 65537 };
    let other = semio_os_spr::atomic_group::AtomicBackboneKey { digest: [4; 32], extent: 65537 };
    let mut order = AtomicGroupOrder::default();
    order.commit("A", AtomicBackbonePart { key, ordinal: 0 }).unwrap();
    assert!(!order.release(&"A", key));
    assert!(!order.abort(&"B", key));
    assert!(!order.abort(&"A", other));
    assert_eq!(order.check(&"A", AtomicBackbonePart { key: other, ordinal: 0 }), Err(AtomicGroupRefusal::Busy));
    assert!(order.check(&"A", AtomicBackbonePart { key, ordinal: 1 }).is_ok());
    assert!(order.abort(&"A", key));
    assert!(order.check(&"B", AtomicBackbonePart { key, ordinal: 0 }).is_ok());
}

#[test]
fn frame_cost_counts_retained_capacity_not_only_length() {
    let port = std::sync::Arc::new(AtomicPortScope { document: "d".into(), actor_generation: 1, plugin: "p".into(), app: "a".into(), instance: 1, actor_uri: "u".into(), document_key: "k".into(), binding_generation: 1 });
    let part = AtomicBackbonePart { key: semio_os_spr::atomic_group::AtomicBackboneKey { digest: [0; 32], extent: 1 }, ordinal: 0 };
    let mut message = Vec::with_capacity(4096);
    message.extend_from_slice(&[1, 1, 0, 1, 0, 8, 43]);
    message.extend_from_slice(&part.encode_header().unwrap()); message.push(7);
    let frame = AtomicMailboxFrame::<(), (), u8> { port, catalog: None, source: None, allowed: Vec::with_capacity(11), message };
    let (_, bytes) = frame.part_and_cost(0, usize::MAX).unwrap();
    assert!(bytes >= 4096 + 11);
    assert_eq!(frame.part_and_cost(0, 4095).err(), Some(AtomicFrameSendRefusal::Invalid));
    let mut excessive = frame;
    let mut document = String::with_capacity(ATOMIC_MAILBOX_SCOPE_MAXIMUM_BYTES + 1);
    document.push('d');
    std::sync::Arc::make_mut(&mut excessive.port).document = document;
    assert_eq!(excessive.part_and_cost(0, usize::MAX).err(), Some(AtomicFrameSendRefusal::Invalid));
}
