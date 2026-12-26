#!/bin/bash
# rustc only, no Cargo. Works in a fresh scratch folder.
cd "$(mktemp -d)" || exit 1
# Unit cache inside the checkout: the stage's argument order (neutral remap inserted BEFORE Cargo's checkout remap)
R=$(pwd -P); RC="rustup run nightly-2026-07-20 rustc"; rm -rf A W out n; mkdir -p A/dep/src A/use/src A/.cache/b/r/m/u/n W/dep/src W/use/src n out/{dep,in,out,worker,fixed}
printf '#[macro_export]\nmacro_rules! say { ($x:expr) => { format!("value {}", $x) }; }\n' > A/dep/src/lib.rs
printf 'pub fn a(x: u32) -> String { dep::say!(x) }\npub fn f() -> &'"'"'static str { file!() }\n#[inline] pub fn g(t: u32) -> String { dep::say!(t) }\n' > A/use/src/lib.rs
cp A/use/src/lib.rs W/use/src/lib.rs   # worker input root: dependency source absent
(cd A && $RC --crate-name dep --crate-type lib --edition 2021 --emit=metadata,link -C metadata=aa -C extra-filename=-aa --remap-path-prefix=$R/A=. --out-dir $R/out/dep dep/src/lib.rs)
for DBG in "-Cdebuginfo=0" "-Cdebuginfo=2"; do
 F="--crate-name use --crate-type lib --edition 2021 --emit=metadata,link $DBG -C metadata=bb -C extra-filename=-bb --extern dep=$R/out/dep/libdep-aa.rlib"
 (cd A/.cache/b/r/m/u/n && $RC $F --remap-path-prefix=$R/A/.cache/b/r/m/u/n=. --remap-path-prefix=$R/A=. --out-dir $R/out/in $R/A/use/src/lib.rs)
 (cd n && $RC $F --remap-path-prefix=$R/n=. --remap-path-prefix=$R/A=. --out-dir $R/out/out $R/A/use/src/lib.rs)
 (cd W && $RC $F --remap-path-prefix=$R/W=. --out-dir $R/out/worker $R/W/use/src/lib.rs)
 (cd A/.cache/b/r/m/u/n && $RC $F --remap-path-prefix=$R/A=. --remap-path-prefix=$R/A/.cache/b/r/m/u/n=. --out-dir $R/out/fixed $R/A/use/src/lib.rs)
 echo "== $DBG"
 for d in out worker in fixed; do printf '%-7s rmeta %s rlib %s\n' $d $(shasum -a256 out/$d/libuse-bb.rmeta | cut -c1-16) $(shasum -a256 out/$d/libuse-bb.rlib | cut -c1-16); done
 echo "paths recorded (in):"; strings -a out/in/libuse-bb.rlib | grep -o '\./[^ ]*cache[^ ]\{0,30\}' | sort -u | head
 cmp -l out/out/libuse-bb.rmeta out/in/libuse-bb.rmeta | wc -l
done
