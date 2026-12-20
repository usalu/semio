# Scoped Typed Operations Check

No compiler was started: `repo capacity status` reported 487 MB evaluated headroom, below the requested 1.8 GiB minimum, with other requests already waiting. The fleet Cargo-check capability describes a whole-workspace check and exposes no package selector. The local package manifest identifies `semio-plugin-instance-typed-ops`; `SEMIO_LAND_CACHE` was unset in the repo tool environment.

When capacity permits, the scoped check is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --locked --manifest-path 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📦️packages/🦀️rust/Cargo.toml -p semio-plugin-instance-typed-ops --lib`. It checks the package and dependencies, not all workspace targets; dependency recompilation remains possible. Package identity verified in run `20261220T220222974Z-1199-1bo5ta`.
