from pathlib import Path
import subprocess,sqlite3
r=Path.cwd();ticket=r/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
media=(r/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs').read_text();a=media.index('pub struct ArchiveCopyRoot {');b=media.index('\n\n#[doc(hidden)]',a);code=media[a:b]
source=(r/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs').read_text();pending=source.index('if active.state == ActiveDocumentArchiveLoadState::Pending',source.index('pub fn advance_document_archive_load('));decode=source.index('ActiveDocumentArchiveLoadPhase::DecodeParent =>',pending);assert 'ArchiveCopyRoot::capture(' in source[pending:decode], 'target witness is not retained before donor decoding'
program='mod store{pub const MEMBER_OPEN_IDENTITY_BYTES:usize=256;}\n'+code+"""
fn main(){let mut x=ArchiveCopyRoot::capture(\"target\",7,2).unwrap();assert!(x.matches_destination(\"target\",7,2));assert!(!x.matches_destination(\"target\",8,2));assert!(!x.matches_destination(\"target\",7,3));assert_eq!(x.destination_for(\"donor\"),None);assert!(!x.bind_source(\"target\"));assert!(x.bind_source(\"donor\"));assert!(!x.bind_source(\"other\"));assert_eq!(x.destination_for(\"donor\"),Some(\"target\"));}
"""
out=ticket/'🗑️generated/28/copy-predecode';out.mkdir(parents=True,exist_ok=True);rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12);subprocess.run([str(out/'check')],check=True,timeout=5)
db=sqlite3.connect(':memory:');assert db.execute('select ?!=? and ?=? and ?=?',('donor','target',7,7,2,2)).fetchone()[0]==1;assert db.execute('select ?=? and ?=?', (7,8,2,2)).fetchone()[0]==0
print('actual two-phase root and SQLite witness agree')
