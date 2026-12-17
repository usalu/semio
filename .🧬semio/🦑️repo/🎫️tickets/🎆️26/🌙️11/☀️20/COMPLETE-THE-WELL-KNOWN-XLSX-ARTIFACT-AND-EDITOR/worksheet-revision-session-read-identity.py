from pathlib import Path
import json
import hashlib

t=Path(__file__).resolve().parent
d=t/"🗑️generated"/"rev-session"
identity="""#[derive(Clone, Copy, PartialEq, Eq)]
struct ReservedSessionRead {
    lease: (usize, u16, u64),
    generation: u64,
    revision: [u8; 32],
    owner: usize,
}

impl ReservedSessionRead {
    fn capture(read: WorksheetReadView<'_>) -> Option<Self> {
        Some(Self { lease: read.lease?, generation: read.generation, revision: read.revision, owner: read.owner })
    }
}

/// 📦 Holds the actual paid children and result slots across original-source turns."""
for f in (d/"session.rs", t/"worksheet-revision-session-stage.py"):
    s=f.read_text()
    if f.suffix==".rs":
        s=s.replace("/// 📦 Holds the actual paid children and result slots across original-source turns.",identity,1)
        s=s.replace("    settled:bool,binding:","    reserved_read: Option<ReservedSessionRead>,\n    settled:bool,binding:",1)
        s=s.replace("Self{settled:false,binding:","Self{reserved_read:None,settled:false,binding:",1)
        s=s.replace("let mut session=Self::empty();session.binding=Some(binding);", "let mut session=Self::empty();session.binding=Some(binding);session.reserved_read=issuer.read.and_then(ReservedSessionRead::capture);",1)
    else:
        needle='s=change(s,"pub struct WorksheetRevisionSession{"'
        at=s.index(needle)
        s=s[:at]+f"""s=change(s,"/// 📦 Holds the actual paid children and result slots across original-source turns.",{identity!r})
s=change(s,"    settled:bool,binding:","    reserved_read: Option<ReservedSessionRead>,\\n    settled:bool,binding:")
s=change(s,"Self{{settled:false,binding:","Self{{reserved_read:None,settled:false,binding:")
s=change(s,"let mut session=Self::empty();session.binding=Some(binding);", "let mut session=Self::empty();session.binding=Some(binding);session.reserved_read=issuer.read.and_then(ReservedSessionRead::capture);")
"""+s[at:]
    needle="if !read.private_preparation || !read.matches_turn(cx) || read.retained_scratch_read().is_err()"
    assert s.count(needle)==1
    s=s.replace(needle,needle+"\n            || self.reserved_read != ReservedSessionRead::capture(read)",1)
    f.write_text(s)
manifest=d/"manifest.json"
j=json.loads(manifest.read_text())
j[0]["sha256"]=hashlib.sha256((d/"session.rs").read_bytes()).hexdigest()
manifest.write_text(json.dumps(j,ensure_ascii=False,indent=2))
