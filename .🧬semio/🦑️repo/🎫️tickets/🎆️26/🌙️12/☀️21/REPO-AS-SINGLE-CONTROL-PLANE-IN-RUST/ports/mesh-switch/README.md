# Mesh enrolment switch

`SEMIO_MESH_ENROLMENT=off` makes the native `repo` skip the mesh step. The test preload (`🧪️testing/🟨️bun/🏠️home`) sets it, because a `repo` call with a scratch home would otherwise start a second enrolment against the shared store.

Apply: `python3 -I apply.py` checks, `--apply` writes all or nothing. Rust is parsed only, not compiled. Until the installed `repo` is rebuilt, the preload's fresh `ensure.json` stamp is what holds.
