from pathlib import Path
base = (Path(__file__).parent / "spatial-overlap-diagnostic.py").read_text()
base = base.replace("str(d/\x27check.rs\x27),\x27-o\x27", "\x27--test\x27,str(d/\x27check.rs\x27),\x27-o\x27")
base = base.replace("subprocess.run([str(d/\x27check\x27)],check=True)", "subprocess.run([str(d/\x27check\x27),\x27partial_shift_reuses_overlap_until_the_body_moves\x27,\x27--exact\x27,\x27--nocapture\x27],check=True)".replace(",\x27--exact\x27", ""))
exec(compile(base, str(Path(__file__)), "exec"))
