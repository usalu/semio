"""📣️ The gateway prints the guest's `[load-units]` lines when its load trace is on. Host only: a gateway has to be built from the tree.
`--root <tree>`, `--remove`. The file is replaced atomically."""
import os, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs"
OLD = "*cursor+=length+1;if let Some(row)=archive_trace_row(line){"
NEW = '*cursor+=length+1;if line.starts_with(b"[load-units]"){eprintln!("{}",String::from_utf8_lossy(line));}if let Some(row)=archive_trace_row(line){'
text = path.read_text()
before, after = (NEW, OLD) if "--remove" in sys.argv else (OLD, NEW)
if "archive_trace:std::env::var_os" in text and "--remove" not in sys.argv:
    print("applied already")
    raise SystemExit
if NEW in text and "--remove" not in sys.argv:
    before = after = NEW
assert text.count(before) == 1, ("session", text.count(before))
switch = ("trace:PollTrace::enabled(),profile:StageProfile::enabled(),archive_trace:false,", 'trace:PollTrace::enabled(),profile:StageProfile::enabled(),archive_trace:std::env::var_os("SEMIO_LOAD_TRACE").is_some(),')
text = text.replace(before, after)
old_switch, new_switch = switch[::-1] if "--remove" in sys.argv else switch
assert text.count(old_switch) == 1, ("switch", text.count(old_switch))
text = text.replace(old_switch, new_switch)
temporary = path.with_name(path.name + ".forward")
temporary.write_text(text)
os.replace(temporary, path)
print("removed" if "--remove" in sys.argv else "applied")
