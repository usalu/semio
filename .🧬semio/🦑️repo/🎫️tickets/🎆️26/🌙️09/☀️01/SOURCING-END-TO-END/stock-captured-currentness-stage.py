from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
SOURCE=Path("🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🦀️.rs")
TEST=Path("🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🪜️staging/🧪️tests/🦀️.rs")
anchor="""    /// 🧬️ Stages this original captured lease as source authority without replacing its registry."""
port="""    /// 🗓️ Revalidates the captured Store cursor for an exact requested revision.
    pub fn captured_revision_is_current(&self,revision:[u8;32])->bool {
        self.capture.is_some_and(|(generation,captured)| captured==revision && self.commit_authority_matches(generation,revision))
    }

"""
test_anchor='assert_eq!(read.commit_authority_matches(authority,revision),index<2,"staged freshness follows the actual Store issuer");'
test_patch=test_anchor+'assert_eq!(read.captured_revision_is_current(revision),index<2);assert!(!read.captured_revision_is_current([revision[0]^0xff;32]));'
source=(ROOT/SOURCE).read_text();test=(ROOT/TEST).read_text()
if source.count(anchor)!=1 or test.count(test_anchor)!=1:raise SystemExit("source or law anchor changed; inspect live files")
new_source=source.replace(anchor,port+anchor,1);new_test=test.replace(test_anchor,test_patch,1)
print("Dry run: captured-revision check and real Store freshness law staged; no source files written.")
