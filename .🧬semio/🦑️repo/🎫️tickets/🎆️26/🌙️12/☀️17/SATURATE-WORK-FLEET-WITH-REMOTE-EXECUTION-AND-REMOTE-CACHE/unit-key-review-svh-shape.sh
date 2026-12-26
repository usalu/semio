#!/bin/bash
# rustc only. The stored shape: 16 differing .rmeta bytes (the crate hash) when the dependency source is hidden.
cd "$(mktemp -d)" || exit 1
R=$(pwd -P); RC="rustup run nightly-2026-07-20 rustc"; rm -rf S out; mkdir -p S/dep/src S/use/src out/{dep,r,h}
printf '#[macro_export]\nmacro_rules! say { ($x:expr) => { format!("value {}", $x) }; }\n' > S/dep/src/lib.rs
printf 'pub fn a(x: u32) -> String { dep::say!(x) }\n' > S/use/src/lib.rs
cd S; $RC --crate-name dep --crate-type lib --edition 2021 --emit=metadata,link -C metadata=aa -C extra-filename=-aa --remap-path-prefix=$R/S=. --out-dir $R/out/dep dep/src/lib.rs
U() { $RC --crate-name use --crate-type lib --edition 2021 --emit=metadata,link -C metadata=bb -C extra-filename=-bb --remap-path-prefix=$R/S=. --extern dep=$R/out/dep/libdep-aa.rlib --out-dir $R/out/$1 use/src/lib.rs; }
U r; mv dep/src/lib.rs dep/src/x; U h
cd $R; wc -c out/{r,h}/libuse-bb.rmeta | head -2; cmp -l out/r/libuse-bb.rmeta out/h/libuse-bb.rmeta | awk '{print $1}' | tr '\n' ' '; echo
