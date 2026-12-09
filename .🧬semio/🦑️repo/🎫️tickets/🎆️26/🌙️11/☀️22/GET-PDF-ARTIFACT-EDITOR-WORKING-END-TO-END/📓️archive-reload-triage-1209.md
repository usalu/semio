# Archive Reload Triage — 2026-12-09

- `media-in-reload3.log` did not reach the diagnostic test. After waiting for memory and being admitted at 2.3 GiB, it was interrupted with exit 130 while compiling dependencies. It cannot confirm the stalled owner's identity.
- `media_in_then_archive_reload_then_edit_and_save_appends_to_the_opened_file` invokes its callback only after the MediaIn exchange completes. The test's `opened` value clones `app.snapshot().unwrap().objects`; `snapshot()` clones the store's `snapshot_ref()`, rather than retaining a `SnapshotRead` lease. This rules out that specific test variable as a lease owner, not other owners.
- `settle_document_archive_load_observed` renews the caller and runs `maintenance_step` on every poll before polling the archive, so a missing fixture maintenance call is not established.
- `drive_retained_store` explicitly waits when the displaced store has outstanding snapshot read leases and its close witness begins with `ReturnedReads`. This remains a hypothesis, not a confirmed cause, until the diagnostic test reaches its idle ceiling and reports its replacement owner.
- The diagnostic code and reduced 45,000 idle-turn ceiling were already present. Restore the original 1,000,000 ceiling after the diagnostic run, as recorded in `📓️acceptance-r79.md`.

## Native diagnostic retries

- `media-in-reload5.log`: the native build reached PDF conformance support but hit ENOSPC before the test. The installed repo's automatic reclaim evicted the lane and queued a cold retry.
- `media-in-reload6.log`: restarted that still-queued retry with `CARGO_PROFILE_TEST_DEBUG=0` and `SEMIO_OFFLOAD=never`. The compiler used `strip=debuginfo`; that observation does not establish that the requested profile environment override passed through the tool registry. It reached PDF model dependencies with 629 MiB free in the shared 40 GiB Rust image. Stopped the owned command with exit 130 before another ENOSPC could trigger automatic lane eviction; the test had not linked or run.
- Terminal cleanup may also be waiting after the 64-poll live stall ceiling: `drive_document_archive_terminal` awaits a terminal replacement and its acknowledgement before retiring archive inputs. The existing diagnostic prints archive target, replacement state and refusal, funded demand, and displaced-store close and lease state. A completed diagnostic remains necessary.
- `media-in-reload8.log`: canonical Cargo exited 2 before compile; the just-installed repo generation did not match a concurrently changed capacity schema. The subsequent installer captured cut `983a9244d16d` and published a matching generation.
- `media-in-reload9.log`: canonical Cargo passed admission after a long memory wait and compiled in warm lane `p315d2`. It reached PDF 1.4 schema/diff after the PDF 1.7 model, but had not linked the test when the shared 40 GiB Rust image fell to 3.9 GiB free. Stopped the owned process gracefully (130) to protect the simultaneous official build. The coordinator measured approximately 15 GiB in that lane, including 12 GiB incremental state. Independent automatic maintenance subsequently removed the entire `p315d2` lane; it is no longer available for reuse. No test verdict was produced.
- Next attempt: after the official build releases the image and sufficient headroom is available, consider canonical `repo cargo` with `CARGO_INCREMENTAL=0`; verify the Cargo child environment and rustc arguments because the provider may apply profile selectors; do not remove active lanes. The diagnostic ceiling and error detail remain in place until the diagnostic completes.

## Incremental-setting audit

The Cargo tool registry inherits `CARGO_*` and does not deny `CARGO_INCREMENTAL`; its environment filter therefore forwards that variable. No production override of it was found in the native Cargo or CLI sources searched. The registry explicitly denies `CARGO_PROFILE_*`, including `CARGO_PROFILE_TEST_DEBUG`; do not infer that this profile environment override reached Cargo from the observed `strip=debuginfo`. Native test policy can inject profile selectors, so verify effective compiler arguments and incremental output during the next real run. No build was launched for this audit.

## Next diagnostic command

After the official receipt or a compatible native generation and sufficient headroom, run:

```sh
SEMIO_REPO_SELF_REINSTALL=off CARGO_INCREMENTAL=0 SEMIO_OFFLOAD=never RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-media-in-tests -- media_in_then_archive_reload_then_edit_and_save_appends_to_the_opened_file --nocapture
```

The repository `.cargo/config.toml` already sets the dev profile to line tables only and third-party package debug information to false. This uses that authored configuration without injecting a prohibited profile override. Verify actual rustc flags and absence of newly generated incremental state on the real run.

## Nonincremental diagnostic

`media-in-reload10.log` used the exact command above and compiled in lane `p3222d`. One observed rustc invocation had no `-C incremental=` flag; `debug/incremental` was empty at inspection. It reached compilation of `semio_s_artifact_stdio_pdf_pdf17_media_in_tests` with no earlier compiler error. The broker estimated that final unit at 6083 MB and queued for 2228 MB additional grant beyond its 3855 MB. To serialize the browser smoke, the owned command was interrupted while waiting and exited 130; no test verdict was produced. At the immediate post-exit check the lane and its empty incremental directory existed, and no process naming the lane remained. Lane retention is not guaranteed against subsequent independent maintenance; check it again before retrying the same command.
