"""🛣️ Parametrises fem-wasm-pipeline.sh and describe-fem.sh by FEM_PROFILE (prototype lane wd, browser lane wf)."""
import io, sys
sys.stdout.reconfigure(encoding="utf-8")
p = "fem-wasm-pipeline.sh"; s = io.open(p, encoding="utf-8").read()
if "FEM_PROFILE" not in s:
    rep = [
        (r"# Usage: [FEM_JOBS=4] fem-wasm-pipeline.sh", r"# Usage: [FEM_JOBS=4] [FEM_PROFILE=browser] fem-wasm-pipeline.sh"),
        (r'mkdir -p "$G" /c/t/wd /c/t/wdb /c/t/wdtmp', 'P="${FEM_PROFILE:-prototype}"; case "$P" in prototype) WD=wd; CFG="$D/native-fem-profile.toml";; *) WD=wf; CFG="$T/native-fem-fast-profile.toml";; esac\nmkdir -p "$G" /c/t/$WD /c/t/${WD}b /c/t/wdtmp'),
        (r"export CARGO_TARGET_DIR='C:\t\wd' CARGO_BUILD_BUILD_DIR='C:\t\wdb'", r'export CARGO_TARGET_DIR="C:\t\$WD" CARGO_BUILD_BUILD_DIR="C:\t\${WD}b" FEM_WASM="C:\t\$WD\wasm32-wasip2\$P\semio_hub_fem_component.wasm"'),
        ("--profile prototype --target wasm32-wasip2", '--profile "$P" --target wasm32-wasip2'),
        ('--config "$(cygpath -m "$D/native-fem-profile.toml")"', '--config "$(cygpath -m "$CFG")"'),
        ("! -name wd ! -name wdb", "! -name wd ! -name wdb ! -name wf ! -name wfb"),
        ("/c/t/wdb/wasm32-wasip2/prototype", "/c/t/${WD}b/wasm32-wasip2/$P"),
        ("/c/t/wd/wasm32-wasip2/prototype", "/c/t/$WD/wasm32-wasip2/$P"),
        ("/c/t/wdb/prototype /c/t/wd/prototype", "/c/t/${WD}b/$P /c/t/$WD/$P"),
        ("F=/c/t/wdb/.build-in-flight", "F=/c/t/${WD}b/.build-in-flight"),
    ]
    for a, b in rep:
        assert a in s, a
        s = s.replace(a, b)
    io.open(p, "w", encoding="utf-8", newline="").write(s)
d = r"C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE/describe-fem.sh"
t = io.open(d, encoding="utf-8").read()
a = r"W='C:\t\wd\wasm32-wasip2\prototype\semio_hub_fem_component.wasm'"
if a in t:
    t = t.replace(a, r'W="${FEM_WASM:-C:\t\wd\wasm32-wasip2\prototype\semio_hub_fem_component.wasm}"')
    io.open(d, "w", encoding="utf-8", newline="").write(t)
print("ok")
