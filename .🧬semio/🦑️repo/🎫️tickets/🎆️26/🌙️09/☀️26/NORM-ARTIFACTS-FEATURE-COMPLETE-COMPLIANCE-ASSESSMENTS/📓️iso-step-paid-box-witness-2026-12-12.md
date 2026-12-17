# ISO STEP Paid Box Witness

The STEP geometry owner already depends on the native session and B-rep engine. An unregistered lower-level test and neutral dimensions fixture now reside in its `🧪️tests/🔬️unit` directory as `iso-box-paid.rs` and `iso-box.tsv`. The vector is width 2, height 3, depth 4; the topology request passes XYZ 2, 4, 3. It exercises original caller turns for session birth, topology construction and effect-backed topology/session retirement and compares observed heap allocations and releases with each receipt.

This is an uncompiled, unregistered first cut, not proof of export, geometry bounds, cancellation, or zero leaks. The existing paid construction test calls `SessionCapture::close_step` with a grant, whereas the current API requires an original allocation effect; the new witness follows the current signature. It still needs its exact integration and typecheck. Rustfmt was not admitted under current capacity and its queued request was cancelled (run 20261212T163717415Z-90201-5g2miv, exit 130).

Next: add geometry test-only job fixture and trace dependencies and a focused test target after source capture permits, then run that target. Extend the witness with three correctly paid stable handle buffers, publication and certified-source access, retained `StepWrite(Metres)`, output transfer and measured retirement; validate its actual generated file using the ticket OCP oracle and bounds 0,0,0–2,4,3 metres, volume 24 m³. No mounted actor or download ACK claim follows from this lower-level test.

## Extended draft

The witness was subsequently extended to stage three separately paid handle buffers, publish the primitive, borrow the authenticated certified solid, drive `StepWrite(Metres)`, and retire the returned output, stable key, publication bookkeeping and session with measured receipts. It asserts the AP203/metre header and parses the emitted text using the first-party reader. This supersedes the earlier statement that publication and STEP writing had not yet been drafted. The source remains **unregistered, uncompiled and unrun**; this is not evidence that the draft compiles or completes. Actual physical bounds and volume still require the independent OCP check, and cancellation and denied grants still need separate tests.

For a future guarded geometry-manifest edit, the STEP workspace already declares `semio-framework-job`; use it with `features = ["testkit"]` under dev-dependencies. Add `semio-framework-trace` as a dev-dependency at `../../../../../../../../../../../../../🧰️framework/🔨️modules/⏱️trace/📦️packages/🦀️rust`, and register the target `iso_box_paid` at `../../🧪️tests/🔬️unit/iso-box-paid.rs`. Both resolved paths exist. These changes have not been made. The draft's initial plan call and final output transfer are not individually allocation-observed; account for those boundaries before treating it as complete owner custody evidence.

## Reconstructed geometry and independent acceptance

The draft now parses its own emitted STEP and invokes the existing mass-properties owner to compare all six bounding coordinates with `0 0 0 2 4 3` and volume with `24`. The neutral vector is mapped width/depth/height; `BoxGeometry::corners` confirms origin-to-positive-XYZ construction. The witness writes the exact output only when `SEMIO_ISO_STEP_WITNESS_OUTPUT` is set to a path inside this ticket's `🗑️generated`; no file has been produced yet.

Once the registered managed test runs successfully with that variable set, invoke the existing test-only OCP reader (set `UV_CACHE_DIR` to this ticket's `🗑️generated/step-oracle-uv-cache` and `UV_PYTHON_DOWNLOADS=never`):

```text
repo tools exec --light uv -- run --no-project --python 3.14 --with cadquery-ocp-novtk==8.0.1.1.0 python <ticket>/🧰️scripts/iso-step-oracle.py <ticket>/🗑️generated/iso-box.step --schema ap203 --unit metre --bounds-m 0 0 0 2 4 3 --volume-m3 24
```

This checks OCCT transfer, one valid solid, SI-converted physical bounds and volume, declared unit, schema and the actual file hash. The existing oracle was previously calibrated on separate fixtures; it has not yet been run on this writer's bytes. Python's managed environment has neither tree-sitter nor tree-sitter-rust, and the light rustfmt request was deferred by capacity; no syntax or native result is claimed.

## Native test ownership audit

The STEP geometry package is in the separate STEP workspace. Its geometry package appears in nine Cargo locks, all currently lacking job and trace edges; adding those dev dependencies to geometry would require lock reconciliation beyond this witness. The existing Flow B-rep native test package `semio-s-plugin-flow-brep-tests` directly supplies the geometry, session, job testkit, value, and trace dependencies. It lacks only the queries crate used by the draft’s first-party mass-properties checks. The reconstructed public `Body.vertices` store exposes each vertex `position`, so the test can check box vertex extents through the already available representation API, while the independent OCP oracle remains responsible for solid validity, physical bounds and volume. This permits an integration target registered in the existing Flow test package without new dependency edges; it has not yet been registered or compiled. Its workspace lock already contains the existing test package and dependencies. No claim follows for browser publishers or cancellation.

## Flow test registration

The draft and unchanged neutral vector moved to `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/iso-box-paid.rs` and `iso-box.tsv`, registered as `iso-box-paid` in the existing Flow B-rep native test package. The test checks reconstructed vertex bounds; independent OCP acceptance remains required for solid validity, geometric bounds and volume. No dependency or lock edit: Flow lock SHA-256 remained `683a1db0ab232e21b06a2559b4781337a4198b12c6246b91b1a3f99f353e261c`. Witness SHA `50317606ef2c30c41324b5853de8c0cf4c0f514e4143e3e05c19f12edaeb39e7`, vector SHA `363a6475539d40b1699eff42aac60abef3eebc4fd40ae6e79b9565824541bc0c`. It remains uncompiled and unrun.

Run `20261212T164831816Z-24275-4xquh7` is queued under the managed 2,400 MB / one-job gate with the ticket output path absolute. An initial unadmitted request `20261212T164814025Z-23692-i89que` was cancelled (130) to correct its relative output path before Cargo startup.

Run `20261212T164831816Z-24275-4xquh7` compiled the witness but failed its first construction sequence with `OwnershipLimit: index insertion requires an admitted backing slot`; no STEP output or OCP result exists. Existing constructor law uses the same original caller and `cursor.step(cx)` without any external slot prerequisite. The session construction owner advances phase 1 after one `reserve_insert_step`, whereas the current paged-list reservation can spend that turn on metadata without making a payload slot available. Phase 2 then attempts `insert_reserved` too early. The owner and its phase-assuming construction laws require reconciliation; no production fix was made in this audit.

## Cold claims reservation repair

Active Base/Energy admission logs and Norm lock scan showed no session owner in their selected closures. A language-neutral `minimumColdReservationTurns` vector and focused construction law now check denial without effects, each funded reservation receipt and allocation, eventual slot readiness and paid cancellation/closure. The existing phase law permits repeated paid reserve turns and its capture-close helper uses the current original-effect API. The guarded owner retains phase 1 until the index reports zero remaining allocation demand, rather than advancing after a metadata-only turn. Owner SHA-256 `6f48b1e8bf9fb22c5e0debc8d3ad449f989baed6c8d57482f40918114a027bc1` to `5fcd1904fabd680cbb96d0df1496bf6a5d2d1716ec7c782f3f14a83ae37863c3`. STEP retry `20261212T174421102Z-78403-u2h8t8` is queued; construction law has not yet been compiled.

Run `20261212T174421102Z-78403-u2h8t8` passed the paid STEP round trip (one test). Independent OCP run `20261212T180516200Z-18037-o8ripc` passed one valid AP203 metre solid, bounds within 1e-10 m of (0,0,0)–(2,4,3), volume 24.0 m³, SHA-256 `4b321d5f8e4a181023637e6b08e8eb85dbfecba270c05bae09c8e624acf1e150`. This is lower-level evidence, not an actor or download proof. The separate session-construction law run `20261212T180529813Z-20478-e5wwl3` is pending.
