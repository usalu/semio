from pathlib import Path
import difflib,hashlib,importlib.util,json,sys
ticket=Path(sys.argv[1]); a=ticket/"🗑️generated"; stage=a/"s"; tree=stage/"tree"
for id,expected in [("20261213T191227007Z-44779-mxmkv9",1),("20261213T191434582Z-51673-q3xj9g",101)]:
 run=json.loads((Path(".cache/f/runs")/id/"run.json").read_text())
 assert run["state"]=="failed" and run["exitCode"]==expected
spec=importlib.util.spec_from_file_location("stage_pdf",ticket/"stage-pdf-source-1859.py"); m=importlib.util.module_from_spec(spec);sys.dont_write_bytecode=True; spec.loader.exec_module(m)
[[p, added, measure]]=list(m.patch_group((a/"reserved-admission-measured-1926.patch").read_text()))
[[other, other_added, archive]]=list(m.patch_group((a/"paged-archive-call-1928.patch").read_text()))
assert other==p and not added and not other_added
base=p.read_text()
assert hashlib.sha256(base.encode()).hexdigest()=="4eb75be445f22f595dbe09297ccad8f03346463916c346ba1d91c547f109a6ff"
assert p.read_bytes()==(Path("/Users/ueli/.lv/o/3f08/st-agent-765fce")/p).read_bytes()
s=m.patched_text(base,measure)
assert s==(a/"reserved-admission-measured-1926.rs").read_text()
archive_only=m.patched_text(base,archive)
changed=difflib.SequenceMatcher(a=base.splitlines(keepends=True),b=archive_only.splitlines(keepends=True),autojunk=False).get_opcodes()
base_lines=base.splitlines(keepends=True); edited_lines=archive_only.splitlines(keepends=True)
for effect,i,j,n,k in changed:
 if effect=="equal":continue
 prior="".join(base_lines[i:j]); new="".join(edited_lines[n:k])
 assert prior and s.count(prior)==1
 s=s.replace(prior,new)
patch=a/"pdf-framework-staged-repair-1928.patch"
with patch.open("x",encoding="utf-8") as file:
 file.writelines(difflib.unified_diff(base_lines,s.splitlines(keepends=True),fromfile=str(p),tofile=str(p)))
reviewed = {"🦀️.rs":"5e2f05a98a60eab09bf552c71a0aeeb936614dc001887d9a8380ffcb3749980e","⚙️producer.rs":"5d67631af1fbf4d03ae490d4bbf41f4c1509ad11aca69ff31c683ad96e216f07","🧪️.rs":"54ffa18dbd30be65d0c8ce911f7d46fc9cf41270d68de3fdaeb88ca9faf0cc9b"}
source_updates={}
for path,added,hunks in m.patch_group((a/"pdf-source-cancel-test-1924.patch").read_text()):
 assert not added and path.name in reviewed
 target=m.checked_path(tree/path)
 data=target.read_bytes()
 assert hashlib.sha256(data).hexdigest()==reviewed[path.name],path
 assert not path.exists(),path
 source_updates[target]=m.patched_text(data.decode(),hunks)
assert len(source_updates)==3
m.main(stage,[patch])
for path,text in source_updates.items():
 tmp=m.checked_path(path.with_suffix(".tmp"))
 with tmp.open("x",encoding="utf-8") as file:file.write(text)
 tmp.replace(path)
 print(hashlib.sha256(path.read_bytes()).hexdigest(),path.relative_to(tree))
