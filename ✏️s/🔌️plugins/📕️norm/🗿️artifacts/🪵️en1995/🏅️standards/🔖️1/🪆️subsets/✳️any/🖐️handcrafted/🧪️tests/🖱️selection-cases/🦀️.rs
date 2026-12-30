//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<En1995Snapshot> {
    let mut document = En1995Snapshot::full_showcase();
    let (mut member, mut connection) = (document.members[0].clone(), document.connections[0].clone());
    let (members, connections) = ([member.id.clone(), "second-member".to_owned()], [connection.id.clone(), "second-connection".to_owned()]);
    (member.id, connection.id) = (members[1].clone(), connections[1].clone());
    document.members.push(member);
    document.connections.push(connection);
    let windows = [super::ROLE_KMOD, super::ROLE_NOTCH, super::ROLE_CHARRING].into_iter().map(|role| (role, "members", members.clone())).chain([(super::ROLE_FASTENERS, "connections", connections.clone())]).collect();
    SelectionCases { document, windows }
}
