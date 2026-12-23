"""🔎️ Adds the temporary [SEEDS] trace of `authored_results` to the recalculation settle file of an overlay, never of the stage.

`python -I seeds-trace.py <overlay>`; the trace prints only when XLSX_SEED_FIRST is set."""
import pathlib, sys

file = pathlib.Path(sys.argv[1]) / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧮️recalculation/🧾️settle/🦀️.rs"
text = file.read_text(encoding="utf-8")
anchor = "        if stale.is_empty() {\n"
assert text.count(anchor) == 1
if "[SEEDS]" not in text:
    file.write_text(text.replace(anchor, '''        if std::env::var_os("XLSX_SEED_FIRST").is_some() {
            eprintln!("[SEEDS] values {:?} unverified {unverified:?} confirmed {confirmed:?} stale {stale:?}", kept.keys().collect::<Vec<_>>());
        }
''' + anchor), encoding="utf-8")
