# Building the surface engine with its name section (command from raster-build, 2026-12-25, not run by anyone)

Run only after raster-build's component link for 6196 is through and at least 12 GiB are free (7 GiB at the time of writing). `repo capacity run` with 2000 MB; expect 1.5–2 GB in `$OUT`.

```zsh
APP=/private/tmp/p6/app; OUT=<own scratch>/surface-names; BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd "$APP/🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust"
cfg=("${(@f)$("$BUN" -e 'const D="/private/tmp/p6/app/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile"; const m=await import(D+"/🟦️.ts"); for (const s of m.renderCargoProfileConfigurationV1({version:1,mode:"release",target:"wasm32-unknown-unknown",producer:"browser-canvas",operation:"build",compositions:["semio-framework-surface-component"]},"🧰️framework/Cargo.toml","repository").selectors) console.log("--config="+s)')}")
repo capacity run --memory=2000 -- env CARGO_TARGET_DIR="$OUT/t" CARGO_BUILD_BUILD_DIR="$OUT/b" CARGO_BUILD_JOBS=4 SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_BUILD_MODE=release cargo build --locked --lib --manifest-path "$PWD/Cargo.toml" --profile release --target wasm32-unknown-unknown "${cfg[@]}" --config='profile.release.strip="none"'
/Users/ueli/.l/f252/x/p-1d6af6d1/m/cargo/home/bin/wasm-bindgen "$OUT/t/wasm32-unknown-unknown/release/semio_framework_surface_component.wasm" --out-dir "$OUT/pkg" --typescript --target web --out-name framework_surface
```

Output `$OUT/pkg/framework_surface_bg.wasm`; without the name section it should be close to the shipped 4,429,903 bytes.
