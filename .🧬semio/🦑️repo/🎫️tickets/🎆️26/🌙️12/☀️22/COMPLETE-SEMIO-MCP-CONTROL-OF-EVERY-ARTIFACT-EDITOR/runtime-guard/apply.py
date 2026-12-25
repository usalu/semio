"""Folder storage never drops history on a conditional save, and compaction keeps a log whose history was shortened. apply.py live | apply.py copy (copy only between builds)."""
import os,sys
ROOT='/Users/ueli/Documents/semio'; BASE=os.environ.get('APPLY_ROOT') or (ROOT if sys.argv[1]=='live' else ROOT+'/.cache/native-mcp/src')
P='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/'
def edit(path,old,new):
    p=os.path.join(BASE,path); s=open(p,encoding='utf8').read()
    if path.endswith('compaction.rs') and 'fn shortened_document' in s and 'shortened_document(&mut file)?' in s: print('already (a newer form)',path); return
    if new in s: print('already',path); return
    assert s.count(old)==1, (p,old[:80],s.count(old))
    open(p,'w',encoding='utf8').write(s.replace(old,new)); print('edited',path)
F=P+'📥️lifted/🔄️sync/🦀️.rs'
head='    pub async fn write_snapshot_if_current(&self, document_id: &str, schema: &str, expected: (&[u8], &[u8]), archive: Option<&[u8]>, pack: &[u8], spr: &[u8]) -> Result<Option<Option<Vec<u8>>>, semio_os_vcs::VcsError> {\n'
edit(F,head,head+'        Self::refuse_dropped_history(expected.1, spr).await?;\n')
anchor='    /// 🗃️ Appends one indivisible recursive-document archive event.\n'
edit(F,anchor,'''    /// 🧷️ A conditional save never drops history: every edit and transition of the stored log stays in the saved one. Bytes that hold no history log constrain nothing.
    async fn refuse_dropped_history(stored: &[u8], next: &[u8]) -> Result<(), semio_os_vcs::VcsError> {
        if stored == next { return Ok(()) }
        let Ok(held) = semio_os_store_sync::spr_op_ids(stored).await else { return Ok(()) };
        if held.is_empty() { return Ok(()) }
        let saved = semio_os_store_sync::spr_op_ids(next).await.unwrap_or_default();
        let dropped = held.difference(&saved).count();
        if dropped == 0 { return Ok(()) }
        Err(semio_os_vcs::VcsError::Backbone(format!("document.history-shortened: the save would drop {dropped} of {} stored history entries, nothing was written / Das Speichern würde {dropped} von {} gespeicherten Verlaufseinträgen verwerfen, es wurde nichts geschrieben", held.len(), held.len())))
    }
'''+anchor)
C=P+'📥️lifted/🔄️sync/🧹️compaction.rs'
gate="""        return Ok(false);
    }
    let staged = path.with_file_name"""
edit(C,gate,"""        return Ok(false);
    }
    if let Some(document) = shortened_document(&mut file)? {
        eprintln!("[semio-store] compaction refused: the newest record of {document} lacks history an earlier record holds, so {} keeps both / Verdichtung verweigert: der neueste Eintrag von {document} enthält Verlauf eines früheren nicht, beide bleiben erhalten", path.display());
        return Ok(false);
    }
    let staged = path.with_file_name""")
head="""/// 🧹️ Rewrites the locked log"""
edit(C,head,"""/// 🧷️ The first document whose newest record no longer holds every edit and transition of an earlier one. A history verb or a load keeps them all, so compacting such a log would delete the only copy.
fn shortened_document(file: &mut File) -> io::Result<Option<String>> {
    let history = |event: &_| -> io::Result<Option<std::collections::HashSet<String>>> {
        let (_, spr) = FolderEventLogStorage::event_pair(event).map_err(|error| io::Error::new(ErrorKind::InvalidData, error.to_string()))?;
        Ok(semio_framework_async::block_on(semio_os_store_sync::spr_op_ids(&spr)).ok())
    };
    let mut newest = HashMap::<String, std::collections::HashSet<String>>::new();
    for event in FolderEventLogStorage::events_from(file).map_err(|error| io::Error::new(ErrorKind::InvalidData, error.to_string()))?.iter().rev() {
        if !matches!(event.kind, DOCUMENT_PUT_EVENT | DOCUMENT_ARCHIVE_PUT_EVENT) { continue }
        match newest.get(&event.key) {
            None => { newest.insert(event.key.clone(), history(event)?.unwrap_or_default()); }
            Some(kept) => if history(event)?.is_some_and(|held| !held.is_subset(kept)) { return Ok(Some(event.key.clone())) },
        }
    }
    Ok(None)
}

"""+head)
