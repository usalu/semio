#!/bin/bash
# rustc only, no Cargo. Works in a fresh scratch folder.
cd "$(mktemp -d)" || exit 1
# usage: exp.sh  — stand-alone rustc experiment, no cargo
set -u
R=$(pwd -P); RC="rustup run nightly-2026-07-20 rustc"
rm -rf A B n out; mkdir -p n out
for c in A B; do mkdir -p $c/dep/src $c/use/src $c/use/data
cat > $c/dep/src/lib.rs <<'R'
#[macro_export]
macro_rules! say { ($x:expr) => { format!("value {}", $x) }; }
#[macro_export]
macro_rules! boom { () => { panic!("boom {}", 1) }; }
pub fn d() -> u32 { 1 }
R
cat > $c/use/src/lib.rs <<'R'
pub fn a(x: u32) -> String { dep::say!(x) }
pub fn b() { dep::boom!() }
pub fn f() -> &'static str { file!() }
pub fn l() -> &'static std::panic::Location<'static> { std::panic::Location::caller() }
pub fn m() -> &'static str { module_path!() }
pub const I: &str = include_str!("../data/x.txt");
#[inline] pub fn g<T: std::fmt::Display>(t: T) -> String { dep::say!(t) }
R
echo data > $c/use/data/x.txt
done
V=$($RC -vV | sed -n 's/^commit-hash: //p')
dep() { (cd $R/$1 && $RC --crate-name dep --edition 2021 --crate-type lib --emit=metadata,link -C opt-level=$OPT $DBG -C metadata=aa -C extra-filename=-aa --remap-path-prefix=$R/$1=. --out-dir $R/out/$1dep dep/src/lib.rs); }
# old: compiled in the checkout with relative names
old() { (cd $R/$1 && $RC --crate-name use --edition 2021 --crate-type lib --emit=dep-info,metadata,link -C opt-level=$OPT $DBG -C metadata=bb -C extra-filename=-bb --remap-path-prefix=$R/$1=. --extern dep=$R/out/$1dep/libdep-aa.rlib --out-dir $R/out/$2 use/src/lib.rs); }
# new: neutral directory, absolute names
neu() { (cd $R/n && $RC --crate-name use --edition 2021 --crate-type lib --emit=dep-info,metadata,link -C opt-level=$OPT $DBG -C metadata=bb -C extra-filename=-bb --remap-path-prefix=$R/n=. --remap-path-prefix=$R/$1=. --extern dep=$R/out/$1dep/libdep-aa.rlib --out-dir $R/out/$2 $R/$1/use/src/lib.rs); }
sum() { for f in libuse-bb.rmeta libuse-bb.rlib; do shasum -a 256 $R/out/$1/$f | cut -c1-12; done | tr '\n' ' '; }
for cfg in "0 " "3 " "0 -Cdebuginfo=2"; do
 OPT=${cfg%% *}; DBG=${cfg#* }; echo "== opt=$OPT $DBG"
 mkdir -p out/oS out/oH out/nS out/nH out/nB out/Adep out/Bdep; dep A; dep B
 old A oS; neu A nS; neu B nB
 mv A/dep/src/lib.rs A/dep/src/lib.rs.h; mv B/dep/src/lib.rs B/dep/src/lib.rs.h
 old A oH; neu A nH
 mv A/dep/src/lib.rs.h A/dep/src/lib.rs; mv B/dep/src/lib.rs.h B/dep/src/lib.rs
 echo "old  source-readable $(sum oS)"; echo "old  source-hidden   $(sum oH)"
 echo "new  source-readable $(sum nS)"; echo "new  source-hidden   $(sum nH)"; echo "new  checkout B      $(sum nB)"
 cmp -l out/oS/libuse-bb.rmeta out/oH/libuse-bb.rmeta | wc -l; ls -l out/oS/libuse-bb.rmeta out/oH/libuse-bb.rmeta | awk '{print $5}'
 echo "-- old-readable vs new, strings with paths:"
 for d in oS oH nS; do echo "$d: $(strings -a out/$d/libuse-bb.rlib | grep -E 'use/src|dep/src|data/x|/n/|scratchpad' | sort -u | tr '\n' ' ' | cut -c1-400)"; done
 cat out/nS/use-bb.d | head -4
 rm -rf out/*
done
