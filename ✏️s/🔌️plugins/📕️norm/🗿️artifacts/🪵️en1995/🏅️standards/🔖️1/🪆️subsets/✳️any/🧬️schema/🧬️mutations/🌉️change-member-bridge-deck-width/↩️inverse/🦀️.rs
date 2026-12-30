use crate::change_member_bridge_deck_width::ChangeMemberBridgeDeckWidth;

use semio_s_artifact_norm_en1995_model::En1995Snapshot;
pub fn inverse(payload: &ChangeMemberBridgeDeckWidth, base: &En1995Snapshot) -> Option<crate::change_member_bridge_deck_width::ChangeMemberBridgeDeckWidth> {
    let Some(item) = base.members.iter().find(|item| item.id == payload.member_id) else { return None; };
    Some(ChangeMemberBridgeDeckWidth { member_id: payload.member_id.clone(), new_value: item.bridge_deck_width_m })
}
