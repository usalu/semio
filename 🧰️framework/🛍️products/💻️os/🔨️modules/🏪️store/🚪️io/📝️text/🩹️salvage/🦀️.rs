//! 🩹️ Reading a saved history that holds something the reader refuses: the longest readable prefix, what is left unread and
//! which members are damaged. Nothing here writes; the caller keeps the original bytes and decides what to do.

use semio_os_spr::{decode_history, DecodeOptions, DocumentArchivePack, FrameCursor, HistoryLog, OwnedDocumentMemberPackEntry};

/// 📏️ The fixed header every saved history starts with.
const HEADER_BYTES: usize = 32;
const EDIT_RECORD: u8 = 0x04;
const TRANSITION_RECORD: u8 = 0x43;

/// 📜️ What of one saved history can be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SalvagedHistory {
    /// ✂️ The bytes of the longest prefix that reads; `0` when nothing does.
    pub readable_bytes: usize,
    /// 🔢️ The edits and history steps of that prefix.
    pub kept_steps: usize,
    /// ❓️ The later edits and history steps that could not be read; `None` when the damage hides how many there are.
    pub unread_steps: Option<usize>,
}

/// 🗂️ What of one saved document can be opened, declared field by field for the page that tells the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SalvagedDocument {
    /// 💾️ The archive as it was saved, untouched: what "Download backup" hands out and what is stored as the damaged original.
    pub original: DocumentArchivePack,
    /// 📂️ What "Continue with this state" opens: the readable parent history and the readable members; `None` when nothing reads.
    pub opens: Option<DocumentArchivePack>,
    /// ❓️ See [`SalvagedHistory::unread_steps`], for the parent history.
    pub unread_steps: Option<usize>,
    /// 🧩️ The artifact ids of the members that could not be read and are left out.
    pub damaged_members: Vec<String>,
}

impl SalvagedDocument {
    /// ✅️ Whether the whole document read, so nothing is to be reported.
    pub fn complete(&self) -> bool {
        self.unread_steps == Some(0) && self.damaged_members.is_empty() && self.opens.is_some()
    }
}

async fn read_prefix(spr: &[u8], length: usize) -> Option<HistoryLog> {
    decode_history(&spr[..length], &DecodeOptions::default()).await.ok()
}

fn steps(log: &HistoryLog) -> usize {
    log.edits.len() + log.transitions.len()
}

async fn recorded_steps(spr: &[u8]) -> Option<usize> {
    let mut cursor = FrameCursor::new(spr, HEADER_BYTES as u64).await;
    let mut count = 0;
    loop {
        match cursor.next_frame().await {
            Ok(Some(frame)) => count += usize::from(frame.kind == EDIT_RECORD || frame.kind == TRANSITION_RECORD),
            Ok(None) => return Some(count),
            Err(_) => return None,
        }
    }
}

/// 🩹️ The longest prefix of `spr` that reads. A prefix that reads stays readable when shortened, so the boundary is found by
/// halving.
pub async fn salvage_history(spr: &[u8]) -> SalvagedHistory {
    let mut readable = spr.len();
    let mut log = read_prefix(spr, readable).await;
    if log.is_none() {
        let (mut good, mut bad) = (0, spr.len());
        while bad - good > 1 {
            let middle = good + (bad - good) / 2;
            match read_prefix(spr, middle).await {
                Some(prefix) => (good, log) = (middle, Some(prefix)),
                None => bad = middle,
            }
        }
        readable = good;
    }
    let kept_steps = log.as_ref().map_or(0, steps);
    let unread_steps = recorded_steps(spr).await.map(|recorded| recorded.saturating_sub(kept_steps));
    SalvagedHistory { readable_bytes: if log.is_some() { readable } else { 0 }, kept_steps, unread_steps }
}

/// 🩹️ What of `archive` opens. `member_reads` is the owner of the member decoders: a member it refuses is left out and named.
pub async fn salvage_document_archive(archive: &DocumentArchivePack, member_reads: impl Fn(&OwnedDocumentMemberPackEntry) -> bool) -> SalvagedDocument {
    let parent = salvage_history(&archive.parent_spr).await;
    let (readable, damaged): (Vec<_>, Vec<_>) = archive.members.iter().partition(|member| member_reads(member));
    let opens = (parent.readable_bytes > 0).then(|| DocumentArchivePack { parent_pack: archive.parent_pack.clone(), parent_spr: archive.parent_spr[..parent.readable_bytes].to_vec(), members: readable.into_iter().cloned().collect() });
    SalvagedDocument { original: archive.clone(), opens, unread_steps: parent.unread_steps, damaged_members: damaged.into_iter().map(|member| member.reference.artifact_id.clone()).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn saved(count: u64) -> Vec<u8> {
        let transitions: Vec<semio_os_spr::HistoryTransitionRecord> = (0..count)
            .map(|index| {
                let payload = semio_os_spr::encode_history_transition(&semio_os_spr::HistoryTransition::Revert { mutation_ids: vec![semio_os_spr::MutationId(format!("operation-{index}"))] });
                semio_os_spr::HistoryTransitionRecord { id: format!("step-{index}"), actor: "author".into(), hlt: (1, index + 1, 0), dependencies: Vec::new(), observed: None, payload: semio_os_spr::CausalPayload::try_from_slice(&payload).expect("payload") }
            })
            .collect();
        let log = HistoryLog { doc_id: "document".into(), schema: "schema".into(), edits: Vec::new().into(), transitions: transitions.into(), composition: None, conflicts: Vec::new(), viewer_line: None, viewer_checkpoint: None };
        semio_os_spr::encode_history(&log, &semio_os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() }).await.expect("encode")
    }

    /// ⚖️ LAW: cut anywhere or with any byte flipped, what opens is a readable prefix, never more steps than were saved, and
    /// the loss is reported; a healthy history reads whole.
    #[semio_framework_async_macros::async_test]
    async fn a_damaged_history_opens_up_to_the_damage_and_says_so() {
        let spr = saved(5).await;
        let healthy = salvage_history(&spr).await;
        assert_eq!((healthy.readable_bytes, healthy.kept_steps, healthy.unread_steps), (spr.len(), 5, Some(0)));
        for length in 0..spr.len() {
            let cut = salvage_history(&spr[..length]).await;
            assert!(cut.kept_steps <= 5 && cut.readable_bytes <= length, "cut at {length}");
        }
        for index in HEADER_BYTES..spr.len() {
            let mut damaged = spr.clone();
            damaged[index] ^= 1;
            let found = salvage_history(&damaged).await;
            assert!(found.readable_bytes <= damaged.len() && found.kept_steps <= 5, "flip at {index}");
            assert!(found.kept_steps == 5 || found.unread_steps != Some(0), "flip at {index} loses steps silently");
        }
    }
}
