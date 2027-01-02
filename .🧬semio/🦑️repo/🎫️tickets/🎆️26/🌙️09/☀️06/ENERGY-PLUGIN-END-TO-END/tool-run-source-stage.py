from pathlib import Path
import difflib,hashlib,json,re

ticket=Path(__file__).parent
base=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin')
declaration=base/'📜️declaration/🧩️app/🛬️lifted/⏯️tool-run/🦀️.rs'
builder=base/'🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs'
puzzle=Path('✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️precompute')
changes={}
def splice(path, old, new, count=1):
    before, current=changes.get(path,(path.read_text(),None))
    current=before if current is None else current
    assert current.count(old)==count,(str(path),old,current.count(old))
    changes[path]=(before,current.replace(old,new))

splice(declaration,'    pub snapshot: Arc<A::Snapshot>,','    pub snapshot: Arc<A::Snapshot>,\n    pub snapshot_source: Option<ToolRunJobSource<\'a, A>>,')
before, after=changes[declaration]
changes[declaration]=(before,after+'''
/// 🏪️ A mounted Store can attest the exact head used by a run.
pub struct ToolRunJobSource<'a, A: ArtifactApp> {
    store: &'a semio_os_kernel::ArtifactStore<A::Snapshot, A::Mutation>,
}

impl<'a, A: ArtifactApp> ToolRunJobSource<'a, A> {
    /// 🪪️ Borrows the actual Store without issuing a read lease for unrelated jobs.
    pub fn from_store(store: &'a semio_os_kernel::ArtifactStore<A::Snapshot, A::Mutation>) -> Self {
        Self { store }
    }
}

/// 🔏️ The same immutable snapshot owner and run identity checked against the live Store.
pub struct VerifiedToolRunSnapshot<S> {
    identity: ToolRunIdentity,
    snapshot: Arc<S>,
}

impl<S> VerifiedToolRunSnapshot<S> {
    /// 🧭️ Reads the verified run identity before transferring its snapshot.
    pub fn identity(&self) -> ToolRunIdentity {
        self.identity
    }

    /// 🪶️ Borrows the verified snapshot for preparation before ownership transfer.
    pub fn snapshot(&self) -> &S {
        self.snapshot.as_ref()
    }

    /// 📦️ Transfers the attested pair to the job that consumes it.
    pub fn into_parts(self) -> (ToolRunIdentity, Arc<S>) {
        (self.identity, self.snapshot)
    }
}

impl<A: ArtifactApp> ToolRunJobRequest<'_, A> {
    /// 🎫️ Attests a run snapshot against the mounted Store's original publication authority.
    pub fn verify_run_snapshot(&self) -> Result<Option<VerifiedToolRunSnapshot<A::Snapshot>>, semio_framework_value::ValueError> {
        let Some(source) = self.snapshot_source.as_ref().filter(|_| self.purpose == ToolRunJobPurpose::Run) else {
            return Ok(None);
        };
        let generation = source.store.generation();
        let read = source.store.snapshot_read_original()?;
        if !std::ptr::eq(read.get(), self.snapshot.as_ref()) || !read.commit_authority_matches(generation, self.identity.base_revision) {
            return Ok(None);
        }
        Ok(Some(VerifiedToolRunSnapshot { identity: self.identity, snapshot: Arc::clone(&self.snapshot) }))
    }
}
''')
splice(builder,'            config: stores.config_store.snapshot_owner(),','            snapshot_source: Some(semio_plugin_decl_app::tool_run_contract::ToolRunJobSource::from_store(&stores.store)),\n            config: stores.config_store.snapshot_owner(),')
for path,count in [(puzzle/'🖌️brush/🦀️.rs',1),(puzzle/'🪣️fill/🦀️.rs',1),(puzzle/'🪣️fill/🧪️tests/🔬️unit/🦀️.rs',2)]:
    before=path.read_text()
    lines=before.splitlines(keepends=True)
    offsets=[i for i,line in enumerate(lines) if re.search(r'ToolRunJobRequest(?:::<[^\n]*>)? \{\s*$',line)]
    assert len(offsets)==count,(str(path),offsets)
    for start in reversed(offsets):
        i=next(i for i in range(start+1,start+14) if lines[i].lstrip().startswith('receiving:'))
        lines.insert(i+1,lines[i][0:len(lines[i])-len(lines[i].lstrip())]+'snapshot_source: None,\n')
    changes[path]=(before,''.join(lines))

out=ticket/'🗑️generated'/'trs'
out.mkdir(parents=True,exist_ok=True)
patch=[]
pins={}
for index,(path,(before,after)) in enumerate(changes.items()):
    pins[str(path)]=hashlib.sha256(before.encode()).hexdigest()
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
    (out/f'{index}.rs').write_text(after)
content=''.join(patch).encode()
(out/'changes.patch').write_bytes(content)
(out/'pins.json').write_text(json.dumps(pins,ensure_ascii=False,indent=2)+'\n')
print(f'{len(pins)} exact source preimages, patch {hashlib.sha256(content).hexdigest()}')
