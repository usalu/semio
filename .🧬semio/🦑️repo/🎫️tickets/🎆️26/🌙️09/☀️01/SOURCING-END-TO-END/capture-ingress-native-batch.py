from pathlib import Path
import os
scene=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🕹️selection/🦀️.rs")
editor=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📷change-image-camera/🦀️.rs")
s=scene.read_text(); e=editor.read_text()
needle="/// 🧭️ The topology of the `rows` domain: one flat `object` node per stock kind."
assert s.count(needle)==1 and "fn image_interaction_matches(" not in s
helper=r'''/// 🎯️ Compares a known photo target to its opaque interaction identity without allocation.
pub fn image_interaction_matches(object: &str, photo: &str, selected: &str) -> bool {
    if object.is_empty() || photo.is_empty() || object.len() > 512 || photo.len() > 512 || selected.len() != 70 || !selected.starts_with("photo-") { return false; }
    let mut input = [0u8; 1032];
    input[..8].copy_from_slice(&(object.len() as u64).to_le_bytes());
    input[8..8 + object.len()].copy_from_slice(object.as_bytes());
    input[8 + object.len()..8 + object.len() + photo.len()].copy_from_slice(photo.as_bytes());
    let hash = semio_framework_pack::content_hash(&input[..8 + object.len() + photo.len()]).0;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    selected.as_bytes()[6..].chunks_exact(2).zip(hash).all(|(pair, byte)| pair[0] == HEX[usize::from(byte >> 4)] && pair[1] == HEX[usize::from(byte & 15)])
}

'''
s=s.replace(needle,helper+needle)
needle="/// ✏️ `camera` with one part replaced; positions are metres, angles degrees, the field of view radians."
assert e.count(needle)==1 and "fn admit_captured_photo(" not in e
owner=r'''/// 🧷️ The two full revisions and generation supplied by the owning actor turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CaptureActorStamp { pub document_revision: [u8; 32], pub interaction_revision: [u8; 32], pub interaction_generation: u64 }

/// 🖼️ An owned PNG proposal; serialized values do not confer actor authority.
pub struct CapturedPhoto { pub stamp: CaptureActorStamp, pub object_id: String, pub image_id: String, pub media: semio_s_artifact_sourcing_curation_catalog::object::Media, pub width: u32, pub height: u32 }

/// 🚦️ Holds the proposal on insufficient funding or refusal.
pub enum CapturedPhotoAdmission { Pending(CapturedPhoto), Refused(CapturedPhoto), Ready(SourcingMutation) }

/// 🎯️ Revalidates current revisions, selection and target before moving the original media into a mutation.
/// The caller must own the live actor turn, separately establish its session and paint authority,
/// and pay the mutation's normal retained-effect and retirement costs.
pub fn admit_captured_photo(proposal: CapturedPhoto, actual: CaptureActorStamp, snapshot: &CurationSnapshot, interaction: &protocol::InteractionState, admit: &mut dyn FnMut(u64) -> bool) -> CapturedPhotoAdmission {
    let object = &proposal.object_id; let image = &proposal.image_id;
    if proposal.stamp != actual || object.len() > 512 || image.len() > 512 || object.trim().is_empty() || image.trim().is_empty() || interaction.selection.len() > 32 { return CapturedPhotoAdmission::Refused(proposal); }
    let Some(digest) = proposal.media.sha256.as_deref() else { return CapturedPhotoAdmission::Refused(proposal); };
    if digest.len() != 64 || !digest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) || proposal.media.uri.strip_prefix("blob:") != Some(digest) || proposal.media.media_type != "image/png" || !proposal.media.byte_length.is_some_and(|n| n > 0 && n <= 200 * 1024 * 1024) || proposal.width == 0 || proposal.height == 0 { return CapturedPhotoAdmission::Refused(proposal); }
    let Some(work) = (snapshot.stock_extra.len() as u64).checked_mul((object.len() as u64) + 1).and_then(|v| v.checked_add(8192)) else { return CapturedPhotoAdmission::Refused(proposal); };
    if !admit(work) { return CapturedPhotoAdmission::Pending(proposal); }
    let mut rows = snapshot.stock_extra.iter().filter(|row| row.id == *object);
    let Some(row) = rows.next() else { return CapturedPhotoAdmission::Refused(proposal); };
    if rows.next().is_some() { return CapturedPhotoAdmission::Refused(proposal); }
    let Some(work) = (row.images.len() as u64).checked_mul((image.len() as u64) + 1) else { return CapturedPhotoAdmission::Refused(proposal); };
    if !admit(work) { return CapturedPhotoAdmission::Pending(proposal); }
    let mut photos = row.images.iter().filter(|photo| photo.id == *image);
    if photos.next().is_none() || photos.next().is_some() { return CapturedPhotoAdmission::Refused(proposal); }
    let selected = interaction.selection.get(crate::editor::sourcing::editor_vocabulary::SOURCING_ROWS_DOMAIN).map(|s| s.ids.as_slice());
    let selected_photo = interaction.selection.get(semio_s_artifact_sourcing_curation_scene::domain::SOURCING_IMAGES_DOMAIN).map(|s| s.ids.as_slice());
    let valid = matches!(selected, Some([id]) if id == object) && matches!(selected_photo, Some([id]) if semio_s_artifact_sourcing_curation_scene::domain::selection::image_interaction_matches(object, image, id));
    if !valid { return CapturedPhotoAdmission::Refused(proposal); }
    CapturedPhotoAdmission::Ready(crate::schema::mutations::change_image_media(proposal.object_id, proposal.image_id, proposal.media, Some(proposal.width), Some(proposal.height)))
}

'''
e=e.replace(needle,owner+needle)
tests=editor.parent/"🧪️tests/🔬️unit/🦀️.rs"
t=tests.read_text()
assert "fn captured_photo_guard_refuses_stale_and_unfunded" not in t
t+=r'''
#[test]
fn captured_photo_guard_refuses_stale_and_unfunded() {
    use crate::editor::sourcing::commands::change_image_camera::{admit_captured_photo, CaptureActorStamp, CapturedPhoto, CapturedPhotoAdmission};
    use crate::editor::sourcing::editor_vocabulary::SOURCING_ROWS_DOMAIN;
    use semio_s_artifact_sourcing_curation_scene::domain::{selection::image_interaction_id, SOURCING_IMAGES_DOMAIN};
    use semio_s_artifact_sourcing_curation_catalog::object::Media;
    let stamp = CaptureActorStamp { document_revision: [1; 32], interaction_revision: [2; 32], interaction_generation: 3 };
    let make = || CapturedPhoto { stamp, object_id: OAK.into(), image_id: "view-1".into(), media: Media { uri: format!("blob:{}", "ab".repeat(32)), media_type: "image/png".into(), byte_length: Some(12), sha256: Some("ab".repeat(32)) }, width: 2, height: 3 };
    let mut interaction = protocol::InteractionState::default();
    interaction.selection.insert(SOURCING_ROWS_DOMAIN.into(), protocol::DomainSelection { ids: vec![OAK.into()], ..Default::default() });
    interaction.selection.insert(SOURCING_IMAGES_DOMAIN.into(), protocol::DomainSelection { ids: vec![image_interaction_id(OAK, "view-1")], ..Default::default() });
    assert!(matches!(admit_captured_photo(make(), stamp, &document(), &interaction, &mut |_| true), CapturedPhotoAdmission::Ready(_)));
    assert!(matches!(admit_captured_photo(make(), stamp, &document(), &interaction, &mut |_| false), CapturedPhotoAdmission::Pending(_)));
    let mut stale = stamp; stale.interaction_revision = [4; 32];
    assert!(matches!(admit_captured_photo(make(), stale, &document(), &interaction, &mut |_| true), CapturedPhotoAdmission::Refused(_)));
    interaction.selection.get_mut(SOURCING_IMAGES_DOMAIN).unwrap().ids = vec![image_interaction_id(IPE, "view-1")];
    assert!(matches!(admit_captured_photo(make(), stamp, &document(), &interaction, &mut |_| true), CapturedPhotoAdmission::Refused(_)));
    interaction.selection.get_mut(SOURCING_IMAGES_DOMAIN).unwrap().ids = vec![image_interaction_id(OAK, "view-1")];
    assert!(matches!(admit_captured_photo(make(), stale, &document(), &interaction, &mut |_| true), CapturedPhotoAdmission::Refused(_)));
}

#[test]
fn capture_interaction_matches_existing_projection() {
    use semio_s_artifact_sourcing_curation_scene::domain::selection::{image_interaction_id, image_interaction_matches};
    for (object, photo) in [("a", "b"), ("oak", "view-1"), ("ö", "光")] {
        let identity = image_interaction_id(object, photo);
        assert!(image_interaction_matches(object, photo, &identity));
        assert!(!image_interaction_matches(object, "other", &identity));
    }
}
'''
if os.getenv("CAPTURE_INGRESS_APPLY")=="1":
 scene.write_text(s); editor.write_text(e); tests.write_text(t)
print("capture selection guard staged; actor route and Store receipt not included")
