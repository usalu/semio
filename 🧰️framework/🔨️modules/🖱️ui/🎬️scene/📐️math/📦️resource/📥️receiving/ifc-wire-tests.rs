//! 🧪️ Neutral IFC scalar bytes enter the real native Mesh3d receiving owner.
use super::*;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
#[test]
fn canonical_ifc_wire_reaches_real_mesh_resource_pages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("ifc-mesh-wire.json")).unwrap();
    let hex = fixture["hex"].as_str().unwrap();
    let bytes: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let identity = Mesh3dResourceIdentity { operation: 9, generation: 1, revision: 1, cache_epoch: 1, source_slot: 0 };
    let schema = Mesh3dSchema::triangle_mesh(3, 3);
    let (mut receiver, _) = Mesh3dResourceReceiving::admit(identity, schema, [0; 3], bytes.len(), grant()).unwrap().unwrap();
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant() };
    assert_eq!(receiver.advance(denied).unwrap(), RetainedCloneProgress::default());
    for _ in 0..100_000 {
        if receiver.is_ready() { break; }
        let progress = match receiver.advance(grant()) { Ok(progress) => progress, Err(Mesh3dFault::Busy) => continue, Err(error) => panic!("{error:?}") };
        if progress == RetainedCloneProgress::default() {
            let offset = receiver.geometry_offset();
            let end = offset.saturating_add(4).min(bytes.len());
            match receiver.receive_geometry(offset, &bytes[offset..end], grant()) { Ok(_) | Err(Mesh3dFault::Busy) => {}, Err(error) => panic!("{error:?}") }
        }
    }
    assert!(receiver.is_ready()); let (mut owner, _) = receiver.take_ready(grant()).unwrap(); assert!(receiver.terminal_is_empty()); drop(receiver);
    let lease = owner.lease().unwrap(); assert_eq!(lease.original_geometry_bytes().unwrap(), bytes.len());
    lease.with_original_page(0, |page| assert_eq!(page, bytes.as_slice())).unwrap();
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } match owner.close_step(grant()) { Ok(_) | Err(Mesh3dFault::Busy) => {}, Err(error) => panic!("{error:?}") } }
    assert!(owner.terminal_is_empty());
}
