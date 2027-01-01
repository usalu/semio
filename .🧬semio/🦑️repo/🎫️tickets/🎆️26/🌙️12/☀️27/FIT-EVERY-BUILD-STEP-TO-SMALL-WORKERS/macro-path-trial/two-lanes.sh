set -u; R=/Users/ueli/Documents/semio; U="$R/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"; B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
W=$(mktemp -d /var/tmp/um-XXXXXX); echo "work $W"; NAME=${1:-OTHER_OUTPUT_DIR}; trap 'rm -rf "$W"' EXIT
mkdir -p $W/ws/pathmacro/src $W/ws/pathuser/src
printf '[workspace]\nresolver = "2"\nmembers = ["pathmacro","pathuser"]\n[profile.dev]\ndebug = 0\n' > $W/ws/Cargo.toml
printf '[package]\nname = "pathmacro"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\n' > $W/ws/pathmacro/Cargo.toml
printf 'fn main() {\n    println!("cargo:rerun-if-changed=build.rs");\n    let out = std::env::var("OUT_DIR").unwrap();\n    println!("cargo:rustc-env=%s={out}");\n}\n' $NAME > $W/ws/pathmacro/build.rs
cat > $W/ws/pathmacro/src/lib.rs <<F
use proc_macro::TokenStream;
#[proc_macro]
pub fn answer(_: TokenStream) -> TokenStream {
    if std::env::var("PATHMACRO_NEVER_SET").is_ok() {
        std::fs::write(std::path::Path::new(env!("$NAME")).join("x.rs"), "").unwrap();
    }
    "42u32".parse().unwrap()
}
F
printf '[package]\nname = "pathuser"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\npathmacro = { path = "../pathmacro" }\n' > $W/ws/pathuser/Cargo.toml
echo 'pub fn value() -> u32 { pathmacro::answer!() }' > $W/ws/pathuser/src/lib.rs
cd $W/ws
for lane in a b b; do mkdir -p $W/cache/l/$lane
env -u SEMIO_REMOTE_CACHE_ENDPOINT -u RUSTFLAGS RUSTC_WRAPPER=$B RUSTC="${SCRIPT:-$U/📜️script.ts}" SEMIO_CAS_ROOT=$W/cas SEMIO_UNIT_CACHE_ROOT=$W/cache SEMIO_UNIT_CACHE_LANE=$lane SEMIO_UNIT_CACHE_LANE_ROOT=$W/cache/l/$lane SEMIO_UNIT_CACHE_SLOTS=4 CARGO_TARGET_DIR=$W/cache/l/$lane/t CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never perl -e 'alarm 100; exec @ARGV' cargo build -v -p pathuser 2>&1 | grep -E '^ *(Fresh|Dirty|Compiling|Finished|error)' 
echo "-- lane $lane"; done
for l in a b; do echo "events $l"; python3 -I -c '
import json,sys
for r in map(json.loads,open(sys.argv[1])):print("  ",r["kind"],r["crate"],(r.get("key") or "")[:8],(r.get("reason") or "")[:150])' $W/cache/x/$l.jsonl; find $W/cache/l/$l/t -name "libpathmacro*.dylib"; find $W/cache/l/$l/t -name "libpathmacro*.dylib" | while read d; do shasum $d | cut -c1-12; strings $d | grep -E "/out$|out-dir" | head -2; done; done
