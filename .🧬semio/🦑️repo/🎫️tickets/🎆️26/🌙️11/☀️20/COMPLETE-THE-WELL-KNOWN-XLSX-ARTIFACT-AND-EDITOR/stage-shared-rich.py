from pathlib import Path
import hashlib,json
t=Path(__file__).parent.resolve()
fe=Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🔤️shared-string-table/🦀️.rs")
original=fe.read_text()
needle="    pub(super) fn advance(&mut self, snapshot: &XlsxSnapshot, owner: &[u8], index: usize, buffer: &mut [u8], grant: usize) -> Result<(usize, SharedStringTableStatus), &'static str> {"
replacement=needle+"""
        self.advance_for_namespaces(snapshot,owner,index,buffer,&SPREADSHEETML_NAMESPACES,grant)
    }

    fn advance_for_namespaces(&mut self, snapshot: &XlsxSnapshot, owner: &[u8], index: usize, buffer: &mut [u8], namespaces:&[&str], grant: usize) -> Result<(usize, SharedStringTableStatus), &'static str> {"""
assert original.count(needle)==1
source=original.replace(needle,replacement)
old='self.entry.advance_nth(root, "si", &SPREADSHEETML_NAMESPACES, index, grant)?'
new='self.entry.advance_nth(root, "si", namespaces, index, grant)?'
assert source.count(old)==1
source=source.replace(old,new)+"\n"+(t/"shared-rich-handoff.rs").read_text()
out=t/"🗑️generated"/"shared-rich"
out.mkdir(parents=True,exist_ok=True)
(out/"candidate.rs").write_text(source)
h=lambda x:hashlib.sha256(x).hexdigest()
(out/"manifest.json").write_text(json.dumps({"fe":str(fe),"fe_sha256":h(original.encode()),"snippet_sha256":h((t/"shared-rich-handoff.rs").read_bytes()),"candidate_sha256":h(source.encode())},indent=2)+"\n")
print("base",h(original.encode()),"candidate",h(source.encode()))
