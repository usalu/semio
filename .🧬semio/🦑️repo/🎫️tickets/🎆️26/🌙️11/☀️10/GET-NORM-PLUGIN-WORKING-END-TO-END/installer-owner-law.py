import pathlib,sqlite3
b=pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build")
r=(b/"🚧️limits/🦀️crates/🦀️.rs").read_text()
f=(b/"⌨️command/🛂️admission/🔁️reinstall/✈️flight/🦀️.rs").read_text()
assert "defer_compiler_generated:false" in r.replace(" ","")
assert "#[cfg(test)]\npub(super) fn compile_error_files" not in f
assert "pub(super) fn compile_error_files" in f
db=sqlite3.connect(":memory:")
for segment,expected in [("generated.rs",1),("../escape.rs",0),("dir/file.rs",1),("",0)]:
 got=all(s not in ("", ".", "..") and all(c.isascii() and (c.isalnum() or c in "._-") for c in s) for s in segment.split("/"))
 assert db.execute("select ?1=?2",(int(got),expected)).fetchone()[0]
print("installer source admission law passed")
