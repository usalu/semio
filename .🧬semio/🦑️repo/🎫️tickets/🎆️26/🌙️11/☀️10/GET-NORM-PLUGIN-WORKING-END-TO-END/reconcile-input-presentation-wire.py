from pathlib import Path
import hashlib
import io
import os
import sys
import tarfile
import tempfile

root=Path.cwd()
a=Path(sys.argv[1])
prior={}
next_source={}

def edit(relative,replacements,digest=None):
    f=a/relative
    data=f.read_bytes()
    if digest is not None:assert hashlib.sha256(data).hexdigest()==digest,f
    text=data.decode()
    for before,after in replacements:
        assert text.count(before)==1,(f,before)
        text=text.replace(before,after)
    prior[f]=data
    next_source[f]=text.encode()

edit("🧩️component/🎨️basic-widget-props/🦀️.rs",[
    ("    pub publication_revision: Option<UiPublicationRevision>,\n", """    pub publication_revision: Option<UiPublicationRevision>,
    /// 🪞️ Text shown by an idle field while the canonical value remains its edit source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub presentation: Option<crate::UiText>,
"""),
], "a09a0b184991ec8abfa1add9c11a72ac883829ab1a10a7bc659aff71c4ed6fd5")
edit("🧩️component/🧾️fields/🦀️.rs",[
    ("13 => publication_revision: Option<UiPublicationRevision> });", "13 => publication_revision: Option<UiPublicationRevision>, 14 => presentation: Option<UiText> });"),
    ('assert_eq!(roster.last(),Some(&(13,"publication_revision")));',
     'assert!(roster.contains(&(13,"publication_revision")));assert_eq!(roster.last(),Some(&(14,"presentation")));'),
], "3cfecf17a9b13c3130ffd62b8ef2ac0476e5d5b7be9ac65301c8a44520d86426")
edit("🛡️limits/🧪️tests/🧩️components/🦀️.rs",[
    ('publication_revision: Some(crate::UiPublicationRevision(5)) }',
     'publication_revision: Some(crate::UiPublicationRevision(5)), presentation: Some(ui_text("3,00 m")) }'),
])
edit("🧵️retained/📦️wire/🧾️typed/🟦️.ts",[
    ('"draftTarget", "publicationRevision"]); const snaps',
     '"draftTarget", "publicationRevision", "presentation"]); const snaps'),
    ('publicationRevision: optional(v.publicationRevision, text) });',
     'publicationRevision: optional(v.publicationRevision, text), presentation: optional(v.presentation, text) });'),
])

archive=Path.home()/".local/share/semio/source-recovery/ui-input-presentation-wire-2026-12-13-0037.tgz"
with archive.open("xb") as f:
    os.fchmod(f.fileno(),0o600)
    with tarfile.open(fileobj=f,mode="w:gz") as t:
        for scope,members in (("live",prior),("coherent",next_source)):
            for p,b in members.items():
                member=tarfile.TarInfo(scope+"/"+str(p)); member.size=len(b); member.mode=0o600
                t.addfile(member,io.BytesIO(b))
with tarfile.open(archive,mode="r:gz") as t:
    for scope,members in (("live",prior),("coherent",next_source)):
        for p,b in members.items():assert t.extractfile(scope+"/"+str(p)).read()==b

scratch=Path(__file__).parent/"🗑️generated"
assert all(f.read_bytes()==b for f,b in prior.items())
for p,b in next_source.items():
    assert p.resolve()==root/p and len(str(root/p).encode("utf-16-le"))//2<=256
    with tempfile.NamedTemporaryFile(dir=scratch,delete=False) as t:
        tmp=Path(t.name)
        t.write(b)
    try:
        tmp.chmod(p.stat().st_mode & 0o777)
        assert p.read_bytes()==prior[p],p
        os.replace(tmp,p)
    finally:tmp.unlink(missing_ok=True)
assert all(f.read_bytes()==b for f,b in next_source.items())
print(archive.name,hashlib.sha256(archive.read_bytes()).hexdigest())
