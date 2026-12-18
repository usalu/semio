use super::*;

#[test]
fn exact_surface_view_receipt_round_trips_full_owner_and_sequence() {
    let receipt = SurfaceViewReceipt {
        lifetime: ActorInstanceLifetime { activation_generation: u64::MAX, instance_id: 7, guest_lifetime: u64::MAX - 1 },
        surface: semio_ui_contract::SurfaceId::try_from("7:results").unwrap(),
        view_sequence: u64::MAX,
        revision: 42,
        disposition: SurfaceViewDisposition::Unchanged,
    };
    let json = serde_json::to_value(&receipt).unwrap();
    assert_eq!(json["lifetime"]["activationGeneration"], u64::MAX.to_string());
    assert_eq!(json["lifetime"]["guestLifetime"], (u64::MAX - 1).to_string());
    assert_eq!(json["viewSequence"].as_u64(), Some(u64::MAX));
    assert_eq!(serde_json::from_value::<SurfaceViewReceipt>(json).unwrap(), receipt);
}
