//! 🩹️ Damaged saved logs for laws about them: an unreadable head, a head of another fold version and a damaged edit record.
use super::*;

/// 🩹️ Appends a head record with `payload` under a commit of its own; `None` when `spr` does not end with a commit.
async fn with_head_record(spr: &[u8], payload: &[u8]) -> Option<Vec<u8>> {
    let (chain, sequence, commit_offset) = last_commit(spr).await.ok()??;
    let mut writer = SprWriter::resume_after_commit(spr.to_vec(), chain, sequence, commit_offset).ok()?;
    writer.write_record(REC_HEAD, false, payload, CodecId(0)).await.ok()?;
    writer.commit().await.ok()?;
    Some(writer.into_sink().await)
}

/// 🧨️ `spr` followed by a head whose own bytes do not decode: it reads as [`HistoryHead::Corrupt`].
pub async fn with_unreadable_head(spr: &[u8]) -> Option<Vec<u8>> {
    with_head_record(spr, &[0xff]).await
}

/// ⏳️ `spr` followed by its current head written by another fold version, which no opening takes.
pub async fn with_foreign_fold_head(spr: &[u8]) -> Option<Vec<u8>> {
    let HistoryHead::Current { mut state, edits, transitions, .. } = history_head(spr).await.ok()? else { return None };
    state.get_mut(..4)?.copy_from_slice(&u32::MAX.to_le_bytes());
    let tail = history_head_record(spr, &state, edits as u64, transitions as u64).await.ok()??;
    Some([spr, &tail].concat())
}

/// ✂️ `spr` with one byte of its edit record number `ordinal` changed.
pub async fn with_damaged_edit(spr: &[u8], ordinal: usize) -> Option<Vec<u8>> {
    let mut cursor = FrameCursor::new(spr, HEADER_SIZE as u64).await;
    let mut seen = 0;
    while let Some(frame) = cursor.next_frame().await.ok()? {
        if frame.kind != protocol::REC_EDIT {
            continue;
        }
        if seen == ordinal {
            let at = usize::try_from(frame.offset + frame.frame_len().await / 2).ok()?;
            let mut damaged = spr.to_vec();
            *damaged.get_mut(at)? ^= 0xff;
            return Some(damaged);
        }
        seen += 1;
    }
    None
}
