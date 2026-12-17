from pathlib import Path
import difflib,re,sys

ticket=Path(__file__).parent.resolve()
helper=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
for path in sys.argv[2:]:
    scope["changed_files"](Path(path).read_text())

mounted=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted")
entry=mounted/"🦀️.rs"
session=mounted/"📥️raster-session.rs"
if session.exists() or session.resolve() in scope["staged"]:
    raise ValueError(f"{session} already owns the raster session")
old=scope["staged"][entry.resolve()]
start="mod snapshot_raster_session {\n"
following="\n}\nextern crate semio_os_kernel as store;"
if old.count(start)!=1 or old.count(following)!=1:
    raise ValueError("The exact mounted session has moved")
prefix,module=old.split(start,1)
body,tail=module.split(following,1)
entry_new=prefix+'#[path = "📥️raster-session.rs"]\nmod snapshot_raster_session;\nextern crate semio_os_kernel as store;'+tail
changes=[(entry,old,entry_new),(session,"","//! 📥️ Transfers selected snapshot raster pages through their exact original source.\n"+body+"\n")]
patch="".join("".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}")) for path,before,after in changes)
Path(sys.argv[1]).write_text(patch)
