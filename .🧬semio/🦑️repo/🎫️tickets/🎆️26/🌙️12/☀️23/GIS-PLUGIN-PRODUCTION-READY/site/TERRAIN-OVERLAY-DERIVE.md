# Terrain overlay derive dependency

The held `1518eb069181` GIS compiler report `wtCtVP1` shows 18 E0433 diagnostics in `semio-s-artifact-gis-gisterrain-overlay-commands`, all naming missing `semio_framework_dsl_record` from `DslRecord` derives. The live overlay manifest had the derive crate but lacked the direct runtime crate.

Added the path dependency to the existing `semio-framework-dsl-record` package and its already-resolved edge to the gisterrain standalone and hub lock rows in canonical order. The ticket static check failed before the manifest edit and passed after (`20261228T194553892Z-17487-6lgnwh`), validating package identity and both lock edges via TOML. No compiler was run after the change; the held source was not modified. A fresh managed build remains necessary.

## Remote verification attempt

The signed fleet operation catalog declares `cargo check` with exactly one workspace path and an optional `--lib` flag. The overlay manifest belongs to the standalone gisterrain workspace. A release library check was requested on ready g1-m14 with that workspace (run `20261228T195736267Z-48355-mw3gkg`). It stopped during local replica-cut preparation: the local replica had not written a position for 143 seconds and the operation would wait up to 3,600 seconds. The request was cancelled with exit 130 before remote submission; no result about compilation follows. No local compiler reservation or Pages operation was started.

## g1-m02 retry

Run `20261228T202533591Z-25456-uxliyd` requested `repo fleet run --on g1-m02 cargo check --configuration=release --lib ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain`. During local replica-cut preparation it reported that this machine had written no replica position for 42 seconds and could wait up to 3,600 seconds. The attempt was cancelled immediately per the bounded instruction, exit 130. It did not dispatch to the worker or compile; no local fallback was started and no compiler conclusion follows.

A final bounded retry on g1-m02, run `20261228T202659359Z-29092-gzdfwf`, obtained the requester cut and uploaded the action after 39 seconds. The worker declined with `no-idle-machine`, reporting 0 of the required 3072 MB available; the command exited 2. No remote check ran, and no local fallback or additional retry was started.

## Fleet-selected retry

Run `20261228T202828765Z-33711-1gf5p1` used the same scoped release `cargo check --lib` with `--on any`. The requester cut became available and the action was uploaded after 81 seconds. One selection cycle declined: g1-m11 accepted then refused for `implementation-behind`; g1-m22 had 1838 of the required 3072 MB physical headroom; g1-m17 accepted then refused for memory headroom; g1-m14 was drained. The scheduler listed additional workers as unavailable or busy and entered its retry queue. The request was cancelled there, exit 130. No check executed and no local fallback was used.

## Actual GIS component fleet attempt

Run `20261228T204941711Z-89577-69j01e` requested `repo fleet run --on any --memory=4096 --seconds=3600 run --configuration release --source snapshot semio-hub-gis-component:component:release`. After 96 seconds replica preparation reached worker selection. It exited 2 before dispatch because no eligible worker had the requested 4096 MB headroom: the report listed g1-m14 4071 MB, g1-m11 3838 MB, g1-m15 3620 MB, g1-m17 2846 MB, g1-m06 2428 MB and g1-m16 2223 MB. No compile, link, artifact, or receipt resulted; no fallback or retry was started.

The single 3840 MB component retry, `20261228T205201478Z-96729-ffqmb7`, obtained its current replica cut and uploaded the action after 140 seconds. The selection cycle declined g1-m14 as drained and listed other workers as unavailable or withholding tools; it entered the retry queue and was cancelled there, exit 130. No compilation, linking or artifact receipt occurred, and no local fallback was started.

The official default-reservation attempt `20261228T205545053Z-7890-ou4x6b` reached selection after 90 seconds. g1-m15 and g1-m11 accepted then refused with `input-differs` at `📋️build-owners.json` after checkout catch-up; g1-m22 refused for memory and g1-m14 was drained. The scheduler entered another cycle and selected g1-m06, whose checkout was waiting on the same file; the request was cancelled under the one-cycle limit, exit 130. No compile, link or receipt resulted; no fallback or additional budget retry was started.
