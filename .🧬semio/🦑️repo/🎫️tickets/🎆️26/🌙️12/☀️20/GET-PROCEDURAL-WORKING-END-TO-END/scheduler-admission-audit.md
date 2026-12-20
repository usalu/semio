# Scheduler admission audit

Canonical model run `20261220T121121143Z-7058-80f1kf` failed because admission references `owned_growth::delivery` while the owned-growth root did not declare it. Delivery source exists and uses std only; both standalone and embedded entrypoints load the same admission root. Recursive explicit source and include path check `20261220T122151199Z-21195-wdr3q2` found no other missing path.

A focused supported full-binary compile and owned-growth tests can be requested with `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml --bin semio-build-scheduler owned_growth`. The existing test includes bounded exact child capability validation. This audit did not launch the command or establish a compile verdict.
