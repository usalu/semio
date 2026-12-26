import pathlib,difflib,sys,re,hashlib,json
P='🧰️framework/🛍️products/💻️os/🔨️modules/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8') if rel not in done else done[rel][0]; new=done[rel][1] if rel in done else old
    for a,b in pairs:
        assert new.count(a)==1,(rel[-60:],a[:70],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
S=P+'🏪️store/🚪️io/📝️text/'
C=S+'📦️document-spr-pack-and-history-composition/🦀️.rs'
edit(C,[('/// 📇️ [`print_document_pack`] whose `.spr` closes','''/// 💾️ What a save stores, the snapshot pack and the `.spr`: [`print_document_pack_sealed`] without the textual op log,
/// which names every image of the history as text and is as large as all of them in one buffer.
pub async fn print_document_save<P, Mutation>(envelope: &ArtifactEnvelopeOwners<P, Mutation>, head: Option<semio_os_spr::HistorySeal<'_>>) -> Result<ArtifactPackFiles, VcsError>
where
    Mutation: OpText + OpBinary,
{
    let pack = envelope.vcs.genesis.pack().to_vec();
    let spr = print_document_spr_sealed(envelope, head).await?;
    Ok(ArtifactPackFiles { pack, spr, ops: String::new() })
}

/// 📇️ [`print_document_pack`] whose `.spr` closes''')])
M=S+'🦀️.rs'
t=pathlib.Path(M).read_text(encoding='utf-8'); a=t.index('pub use document_spr_pack_and_history_composition::{'); b=t.index('};',a)
assert 'print_document_pack_sealed' in t[a:b]
edit(M,[(t[a:b],t[a:b].replace('print_document_pack_sealed','print_document_pack_sealed, print_document_save'))])
edit(P+'🏪️store/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs',[('async move { semio_os_store_text_io::text_format::print_document_pack_sealed(envelope,','async move { semio_os_store_text_io::text_format::print_document_save(envelope,')])
edit(P+'🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🦀️.rs',[('let parent = store::os_store::text_format::print_document_pack(stores.store.envelope())','let parent = store::os_store::text_format::print_document_save(stores.store.envelope(), None)')])
I=P+'🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs'
edit(I,[('let files = store::os_store::text_format::print_document_pack(self.stores.store.envelope()).await.map_err(|error| error.into_fault())?;\n                protocol::encode_document_files','let files = store::os_store::text_format::print_document_save(self.stores.store.envelope(), None).await.map_err(|error| error.into_fault())?;\n                protocol::encode_document_files'),
 ('        store::os_store::text_format::print_document_pack(self.stores.store.envelope()).await.map_err(|error| error.into_fault())\n    }','        store::os_store::text_format::print_document_save(self.stores.store.envelope(), None).await.map_err(|error| error.into_fault())\n    }')])
L=P+'🏪️store/🧰️test-support/🦀️.rs'
T=S+'📦️document-spr-pack-and-history-composition/🧪️tests/💾️save/🦀️.rs'
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
(pathlib.Path(sys.argv[1])/'save-without-text-log-on-l2n.patch').write_text(diff,encoding='utf-8'); print(len(done),'files')
