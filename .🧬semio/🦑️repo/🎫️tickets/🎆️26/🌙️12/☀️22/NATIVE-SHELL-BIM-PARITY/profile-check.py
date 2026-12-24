"""⏱️ Times the two halves of the consistency check."""
import importlib.util, pathlib, sys, time
spec = importlib.util.spec_from_file_location("frozen", pathlib.Path(__file__).with_name("frozen-build.py"))
frozen = importlib.util.module_from_spec(spec)
sys.modules["frozen"] = frozen
spec.loader.exec_module(frozen)
start = time.time()
files, missing, breaking = frozen.closure(frozen.DEST)
middle = time.time()
rows = frozen.history({str(p.relative_to(frozen.DEST)) for p in files if p.is_relative_to(frozen.DEST)})
print(f"closure {middle - start:.1f} s, history {time.time() - middle:.1f} s, {len(files)} files, {len(breaking)} breaking, {sum(map(len, rows.values()))} rows")
