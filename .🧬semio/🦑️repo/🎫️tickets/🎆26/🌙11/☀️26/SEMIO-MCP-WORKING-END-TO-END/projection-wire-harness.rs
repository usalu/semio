#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📸️projection.rs"]
mod projection;
use projection::{ProjectionAction as Action, ProjectionReply, ProjectionRequest};
fn main() {
    let req = ProjectionRequest { instance: 1, sequence: 2, operation: 1, action: Action::Poll };
    let bytes = req.encode().unwrap();
    assert_eq!(ProjectionRequest::decode(&bytes), Some(req));
    assert!(ProjectionRequest::decode(&bytes[..bytes.len()-1]).is_none());
    let page = ProjectionRequest { action: Action::Page { offset: 4, maximum: 4 }, ..req };
    let mut reply = page.encode().unwrap()[..28].to_vec();
    reply[..8].copy_from_slice(b"SEMPRJ1O");
    reply.extend_from_slice(&[3,1]); reply.extend_from_slice(&4u64.to_le_bytes()); reply.extend_from_slice(&[1,2]);
    assert_eq!(ProjectionReply::decode(page, &reply), Some(ProjectionReply::Page { offset: 4, terminal: true, data: &[1,2] }));
    let mut produced = Vec::with_capacity(64);
    assert!(ProjectionReply::Page { offset: 4, terminal: true, data: &[1,2] }.encode_into(page, &mut produced));
    assert_eq!(produced, reply);
    reply[20] = 2;
    assert_eq!(ProjectionReply::decode(page, &reply), None);
}
