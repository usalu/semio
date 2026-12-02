use semio_os_spr::OpBinary;
use semio_os_store_backbone::BackboneMessage;
fn main() {
    for (owner, slot, child, bytes) in [("", "content", "child-a", vec![0, 1, 127, 128, 255]), ("outer/child", "model", "模型-1", vec![255, 0, 42])] {
        let msg = BackboneMessage::Member { owner: owner.into(), slot: slot.into(), child_id: child.into(), envelopes: bytes };
        let encoded = msg.encode_op().expect("Rust canonical Member");
        println!("{}", encoded.iter().map(|b| format!("{b:02x}")).collect::<String>());
    }
}
