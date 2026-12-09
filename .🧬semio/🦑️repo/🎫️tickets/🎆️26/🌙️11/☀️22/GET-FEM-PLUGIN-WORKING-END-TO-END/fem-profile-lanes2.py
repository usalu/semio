"""🧷️ Second pass: Windows lane paths via cygpath, per-profile log folder and stamp."""
import io, sys
sys.stdout.reconfigure(encoding="utf-8")
p = "fem-wasm-pipeline.sh"; s = io.open(p, encoding="utf-8").read()
rep = [
    (r'export CARGO_TARGET_DIR="C:\t\$WD" CARGO_BUILD_BUILD_DIR="C:\t\${WD}b" FEM_WASM="C:\t\$WD\wasm32-wasip2\$P\semio_hub_fem_component.wasm"',
     r'export CARGO_TARGET_DIR="$(cygpath -w /c/t/$WD)" CARGO_BUILD_BUILD_DIR="$(cygpath -w /c/t/${WD}b)" FEM_WASM="$(cygpath -w /c/t/$WD/wasm32-wasip2/$P/semio_hub_fem_component.wasm)"'),
    ('mkdir -p "$G" /c/t/$WD', '[ "$P" = prototype ] || G="$G-$P"\nmkdir -p "$G" /c/t/$WD'),
    ("/c/t/wdtmp/pipeline.stamp", "/c/t/wdtmp/pipeline-$P.stamp"),
]
for a, b in rep:
    if b.split("\n")[0] in s and a not in s: continue
    assert a in s, a
    s = s.replace(a, b)
io.open(p, "w", encoding="utf-8", newline="").write(s)
print("ok")
