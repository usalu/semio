//! 🪢️ Which owned members a folder save stores: every edited, imported or added one, never one the guest derives from its owner again.
use semio_os_spr::OwnedDocumentMemberPackEntry;

/// 🪢️ The members a loaded guest derived itself. Storing one unedited would pin it to an owner that has moved on.
#[derive(Clone, Debug, Default)]
pub struct FolderMemberRoster {
    derived: Vec<OwnedDocumentMemberPackEntry>,
}

impl FolderMemberRoster {
    /// 📥️ Loads a stored document through `load`, supplying only members the guest cannot derive: edited ones first, then those it
    /// derived differently, then all of them. `load` answers the live members, or `None` when a loaded guest cannot report them.
    pub fn load<E>(stored: &[OwnedDocumentMemberPackEntry], mut load: impl FnMut(&[OwnedDocumentMemberPackEntry]) -> Result<Option<Vec<OwnedDocumentMemberPackEntry>>, E>, stops: impl Fn(&E) -> bool) -> Result<Option<Self>, E> {
        let mut supplied = with_owners(stored, is_authored);
        let mut retried = false;
        loop {
            let whole = supplied.len() == stored.len();
            supplied = match load(&supplied) {
                Err(fault) if whole || stops(&fault) => return Err(fault),
                Ok(None) if whole => return Ok(None),
                Err(_) | Ok(None) => stored.to_vec(),
                Ok(Some(live)) => {
                    let missing = |member: &OwnedDocumentMemberPackEntry| !holds(&supplied, member) && !holds(&live, member);
                    if whole || !stored.iter().any(missing) {
                        return Ok(Some(Self { derived: live.into_iter().filter(|member| !supplied.iter().any(|given| given.reference == member.reference)).collect() }));
                    }
                    if retried { stored.to_vec() } else { with_owners(stored, |member| holds(&supplied, member) || missing(member)) }
                }
            };
            retried = true;
        }
    }

    /// 📤️ The members of `live` a save stores, with the owners of each, in their order.
    pub fn stored(&self, live: &[OwnedDocumentMemberPackEntry]) -> Vec<OwnedDocumentMemberPackEntry> {
        with_owners(live, |member| !holds(&self.derived, member))
    }
}

/// 🟰️ Whether two rosters store the same members, whatever their ordinals.
pub fn same_folder_members(left: &[OwnedDocumentMemberPackEntry], right: &[OwnedDocumentMemberPackEntry]) -> bool {
    left.len() == right.len() && left.iter().all(|member| holds(right, member))
}

fn holds(members: &[OwnedDocumentMemberPackEntry], member: &OwnedDocumentMemberPackEntry) -> bool {
    members.iter().any(|other| other.reference == member.reference && other.owner == member.owner && other.envelope_pack == member.envelope_pack)
}

fn with_owners(members: &[OwnedDocumentMemberPackEntry], keep: impl Fn(&OwnedDocumentMemberPackEntry) -> bool) -> Vec<OwnedDocumentMemberPackEntry> {
    let positions = members.iter().enumerate().map(|(index, member)| (member.reference.artifact_id.as_str(), index)).collect::<std::collections::HashMap<_, _>>();
    let mut kept = vec![false; members.len()];
    for start in (0..members.len()).filter(|index| keep(&members[*index])) {
        let mut next = Some(start);
        while let Some(index) = next.filter(|index| !kept[*index]) {
            kept[index] = true;
            next = positions.get(members[index].owner.parent.artifact_id.as_str()).copied();
        }
    }
    members.iter().zip(kept).filter(|(_, kept)| *kept).enumerate().map(|(ordinal, (member, _))| OwnedDocumentMemberPackEntry { ordinal: ordinal as u32, ..member.clone() }).collect()
}

fn is_authored(member: &OwnedDocumentMemberPackEntry) -> bool {
    semio_framework_async::block_on(async {
        let Ok((_, spr)) = semio_os_store_text_io::decode_document_pack_bytes(&member.envelope_pack).await else { return true };
        semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default()).await.map_or(true, |log| !log.edits.is_empty() || !log.transitions.is_empty() || !log.conflicts.is_empty())
    })
}
