# Large CAD edit publication

## Snapshot-read capacity

The previous browser investigation found 1,022 of 1,024 snapshot-read slots occupied by returned leases in the composed member store. Its ordinary parent-store maintenance cannot retire those roots. Once the registry runs out of slots, a staged batch cannot capture the next item base, even though prior snapshot readers have returned their leases.

The batch now reclaims returned leases from the store that stages it before capturing the next base and before moving to cursor preparation. The pump runs within the existing per-item work and byte grants. It reuses the publication's registry-retirement slot. If interrupted after accepting a root, the batch's existing close path finishes that root before retiring the registry alias. Outstanding reads still belong to their holders.

The new language-neutral fixture fills every lease slot with returned reads, then publishes two mutations in one edit. The SQLite oracle produced the expected initial count of 1,024 returned reads, final count of zero, one history entry, and final value of 9. The Rust law checks the same values through the store's regular batch path.

- `git diff --check` passed. `repo limits` reported the existing runtime diagnostic `eprintln!` in the bundle module and three crates near their source size bounds.
- The nested Rust include could not be routed directly (blocker `g1-m16-906`). The first crate-root fleet run `20261226T133932608Z-36290-jzn5ef` compiled the new pump against a dependency lacking the new retirement field, so no test executed. This is consistent with a mixed source cut or stale cached dependency.
- A byte comparison found identical versions of all four edited Rust source files on the local host and `g1-m02`. A fixed-worker retry timed out during fleet readiness. Retry `20261226T134535287Z-54434-ss0obb` compiled and started the package suite, which stopped at `store_unit_tests::a_remote_transition_repeating_a_known_id_with_another_payload_is_refused_without_mutation`. The new law had no verdict.
- The exact local Rust selection `20261226T134001401Z-37662-5v4374` found one test and was cancelled while waiting for memory so it did not compete with the release build.
- Fleet run `20261226T134759509Z-60133-bxo2ea` waited for a worker's compiler memory reservation. Run `20261226T135240140Z-76210-bzznrn` found a stale declaration of the abandoned field still present in the replica. The current source documents and reuses the existing retirement slot.

## Issued receiving grant

A browser trace using 500 selected objects reproduced a trap in the child publication's retained receipt settlement on two of four Duplicate attempts. The semantic receipt charged 156,199 bytes against 155,967 still available on one attempt, and 151,944 bytes against 151,721 on the other. The mounted publication used its pre-scope grant to drive and settle the child take, which allowed it to use the budget already charged during receiving setup.

The child publication now uses the durable publication's adaptive receiving primitive. Its quote accounts for the live turn and first-scope costs. The publication advances and settles against the grant actually issued to the callback. Source and receipt failures are preserved using the same structured receiving fault as durable publication.

The language-neutral fixture covers both measured byte differences, bounds each of the other credit dimensions by the callback allowance, and checks a turn whose scope setup would leave zero work. All three cases passed the SQLite oracle. The Rust law shares the fixture. Fleet run `20261226T135649432Z-91440-2vde1y` selected the typed operations crate and stopped at a stale declaration of the abandoned field. A subsequent mesh read proved the corrected declaration on `g1-m02` has the same SHA-256 as the local file. The next offer found that worker busy. Neither native regression has passed yet.

## Frozen diagnostic guest

The previous candidate at `~/.sbc/site-v192p/r/6ec01ca2c6c5` measured the lease failure. Its component dependency record names `~/.sbc/s` as the build source. The frozen store has the existing registry retirement slot, the bounded store-owner retirement entry, and the same retained work interface. The frozen job exposes the adaptive receiving API and its setup quote. The port script added the live pump and call site to the frozen store and the live quote and grant settlement to the frozen child publication. It preserved the other guest sources and recorded the following hashes.

| Module | Original frozen source | Live source | Ported frozen source |
|---|---|---|---|
| Store bundle | `906b65ab2cf0` | `d18f61db834de` | `a3613890bc2b` |
| Private child group | `885719a37b96` | `d4e033231fab` | `8defccad7c06` |

Original source bytes are held in the generated ticket directory. A copy of the previous component was held there until automated disk reclamation removed it. The isolated page tree is `~/.sbc/w-v192r`, cloned from the current `~/.sbc/w-v19`. All 322 links pointing into another private tree were redirected into the clone. The vertex overlay source has SHA-256 `10f3104ec399e5d8c9f1badc5e6e281c63bd067f304e9414384904a8fa7d998d` in the shared tree, the page source, and the isolated clone. The Pages checkout and previous packed diagnostic directory were untouched.

The first local compile was stopped after recovering the prior profile. It used the default release profile, which recompiled unchanged units. Diagnostic run `20261226T140618198Z-26680-lylp8t` passed both repaired Rust crates and reached the CAD model dependency. The continuation `20261226T141951355Z-53639-bxo8sj` kept the named release profile and resumed with two jobs using the finished compiler units.

The host memory guard stopped the two-job run during the final component step. It recorded 5,222 MB in the Cargo process tree, 2,378 MB available on the host, critical pressure, and exit 1. Single-job run `20261226T144022238Z-89764-c7jbsm` reserved 4,100 MB and reused the completed dependencies. The final target's `cargo rustc` invocation adds only `-C link-arg=--threads=1`. Its live compiler arguments also showed the existing `-C lto=off` and `-C embed-bitcode=no`. The Cargo child carried the reservation markers.

Single-job linking finished successfully in 2 minutes 27 seconds. The named component is 742,442,789 bytes and has SHA-256 `1204909fde8e15e5b49637502284935ff0ccb1a8251f00453f15045409c299d7`. The previous component was 741,652,951 bytes. The recovered staging run `20261226T144327530Z-94975-7zh1cb` verified the new component's timestamp and size before materializing it into a fresh browser module directory. The release strip removed 400,607,115 bytes of names and the 338,981,155-byte runtime core has SHA-256 `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02`.

The separately materialized named core was removed after confirming it had no open handles and allocated 739,590,144 bytes. Its recorded SHA-256 is `d024fe495c1d3a3fb7bc0f16857df5cdf97a3213467c050789a0325b368db048`. The named component and the exact native transpiler, SHA-256 `5218290401bbb670bd34cdd447e187941a7782e65077e6526cd1afbe6a530663`, remain available to materialize it again.

The packed build `3c5f0a81d422` is at `~/.sbc/site-v192r` and is served at `http://127.0.0.1:8826/`. Its HTTP entry point matches the exact staged file. Static validation passed with 0 problems, 1,521 files, 110.4 MB, and 127 checked references. A streaming reconstruction independently verified the four compressed parts and reproduced the stripped core byte length and SHA-256.

The browser gate `20261226T144627096Z-562-xmczxb` passed against that exact packed build. It opened and selected all 415 objects, duplicated them to 830 in 8.4 seconds, then duplicated all 830 to 1,660 in 26.7 seconds. Both commands preserved every preceding ID and added the expected number of unique IDs. Reload preserved the exact 1,660 committed IDs. This run took 152 seconds including browser startup, selection, and reload. The same 830-object command had failed on the previous packed diagnostic guest.

The independent large-layer gate `20261226T150903047Z-49995-8dvdev` passed on the same pack. It duplicated 415 to 830 in 8.0 seconds, then changed the layer of the full 830-object selection in 1.8 seconds and preserved the object count. The Pages coordinator staged `3c5f0a81d422` and verified that its content matches the tested pack.
