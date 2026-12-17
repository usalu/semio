# Signed Frozen Release Recovery

## Original private build

Run `20261216T043656348Z-32232-sp0m0k` captured source `a7be83fc35a4953d21ba03421efcd42d1297a5d68f7fc144ac2049955b01b6da` in managed cut `a7be83fc35a4`. Its one-job release lane was `q6ffd49`. Automatic retries reused that lane. Warden interrupted compiler processes during the first two attempts. On the third attempt, the physical compiler gate measured 3.98 GiB free with 4.00 GiB required. The run exited before packaging and produced no signed pair. The managed cut was subsequently retired after its holder exited. The exact replay preflight refused with ENOENT when it attempted to open the cut.

At 06:27 UTC the retained q6 lane contained 539 distinct compiler output receipt keys. Of those keys, 250 were present in the shared local unit-cache index. Repo's cache lookup checks the full unit key, expected output coverage, rebased dependency byte digests, observed environment and CAS object presence before replay. A fresh cut uses that lookup on the normal managed lane and rebuilds any miss. The count measures retained index entries. Actual hits depend on the new cut, compiler and environment.

## Current installed pair

On 2026-12-16 at 06:23 UTC, `private-frozen-compare.ts --installed` used the existing installer verifier to check the frozen receipt's digests and byte counts against both installed executable files. The script rechecked the active pointer after verifying the bytes. The stable public executable matched the installed dispatcher digest. This operation only read the installation.

| Evidence | SHA-256 |
| --- | --- |
| Active generation | `53ec74f0dde0e4a1aa487e766fa29c5c2200d27a77b893897e322d99678559ab` |
| Active pointer | `f2a6fd68c3c7eb3a1cd37871ee5636a9a82f872bb1be5f8334cef0d1fa60f939` |
| Frozen receipt | `141946f19ca58218d195eddfa742d7a3f4dbd5e28b15212e7841d7b4b84f8452` |
| Source cut | `e801932df5e9258b14144f6bd29efa7b966d6ed7c358967238bcd2d17d9d015e` |
| Source observation | `37b8f2830ae32c4b377596a605e11d2322d9ad3794d89deddb2c45bd83b217ce` |
| Build plan | `6a76b9c08423ce7149c90bb681fdd1c4a7249aa31a59ea943a2e7d5e6a2c45cd` |
| Frontend | `4646064a77882c6ef2e23236aaf54b55e1d70abb4654c429f0ad8247a3272b67` |
| Dispatcher and stable public executable | `2b742728bb96b9f0f2f9ca3631ee8a968491295e83b716161e396a8c280daf60` |

The same generation and pair passed a second read-only verification at 06:43 UTC in `20261216T064344750Z-31591-oovq80`. The verifier found no locally retained cut for the installed source digest. The installed source and q6 source are distinct and their relative order is unproven.

## Managed fresh attempt

[The private runner](private-frozen-release.ts) can capture a clean current source cut and hold it with Repo's live process holder. Keep its input open while each separate compiler attempt acquires a scoped lease on the same physical generation and verifies the sealed source receipt and exact digest. This preserves the source pin through terminal compiler failures. The same candidate can run through the private frozen installation and recovery proof before the holder exits.

```text
repo tools exec --light bun -- '<ticket>/private-frozen-release.ts' --prepare --language=en --jobs 1
repo tools exec --light bun -- '<ticket>/private-frozen-release.ts' --plan --language=en --jobs 1 --resume-cut '<managed cut>' '<exact digest>'
repo tools exec --light bun -- '<ticket>/private-frozen-release.ts' --run --language=en --jobs 1 --resume-cut '<managed cut>' '<exact digest>'
```

The no-build placement and job-limit plan passed. The original source capture measured approximately 1.74 GiB of logical inputs. As of 06:24 UTC, both the host and Rust image had about 4.49 GiB free, with Warden in guard. Fresh capture is pending sufficient space for the source and the shared compiler admission floor.

Repo run `20261216T062809647Z-14824-pjv49a` registered holder PID `14868` for current managed cut `4b5bf3683536`, full digest `4b5bf3683536b23a578041a1bbb7d6ab26fa58d1515169faf8520b1c21dcd013`, with 184,626 files and 1,862,724,961 logical bytes. Exact no-build replay passed in `20261216T063333761Z-19547-py635o`. An all-zero digest refused with exit 1 in `20261216T063419531Z-20131-6f7kg8`.

After separate stale-overlay reclamation, measured free space was 23,204,032,512 bytes on the host and 11,373,219,840 bytes on the active Rust image. Warden was calm. The one-job release started in `20261216T063429738Z-20340-wd1vik` using the pinned source. Its holder remains live independently of the compiler.

Run `20261216T063429738Z-20340-wd1vik` selected managed lane `q8a7fe5` and reserved 1.8 GiB with 10.6 GiB free on the Rust image. It stopped before compilation because the pinned CLI library closure contained 18,948 lines against the 18,500-line authored cap. [The source boundary census](cli-source-boundary-census.md) records the current source split and a larger independent extraction.

## Replacement cut after the runtime adoption extraction

Repo run `20261216T064624596Z-35179-v8vdo9` captured and retained cut `3e96b667587b` (full SHA-256 `3e96b667587b30a658c63f3f394c81a5e002879443fee5a943eb5961d8d8bd45`), 184,662 files and 1,862,902,100 bytes, with holder PID 35211. The snapshot matches the live-at-capture digests of the typed runtime adoption source, fleet archive contract, and both CLI and adoption manifests.

The capture's normal lock settlement refreshed the private staged Cargo.lock to `e0512b39901fd4f8a27db3e28f356cc65a96b1577fcd0bb80bb0ba6a1a3319cb`. Compared with the live lock, the only package diff was two existing interpreter dependencies added to the `semio-os-mcp-workspace` row. The CLI and adoption package rows are equal. Repo settled the lock inside the staged copy.

The one-job build launched as `20261216T065039725Z-42009-0slbu7` with 18,611,400,704 bytes free on the host and 11,370,356,736 bytes on the active Rust image. Both managed source holders remained live during the handoff.

Replacement lane `q0571dd`, product `0571dd437981156fae382c973708822761d58eb10cad7d4957202224760a52f4`, admitted all 555 authored units after 4,651 source reads and planned 594 total compilation units. The CLI library used 18,294 active lines out of 18,500. The one-core compiler started on the shared image.

The failed cut's holder exited cleanly on stdin EOF after the replacement passed admission. The current cut moved from its preparation process to authenticated scoped holder `20261216T071100421Z-75250-538sd2` (PID 75262). The existing generation authority registered the scoped lease before the original preparation process exited. The holder emitted its observed shared-resource progress after 45 seconds. The producer owns a separate scoped lease for the same cut.

```text
repo tools exec --light bun -- '<ticket>/private-frozen-release.ts' --hold --language=en --resume-cut '<managed cut>' '<exact digest>'
```


## Later source capture

With the original release still compiling in `q0571dd`, Repo captured the later source under run `20261216T074549043Z-45481-hcjh1c`. The new cut is `/Users/ueli/.lv/o/3f08/c/d7ee2c92eb02` with SHA-256 `d7ee2c92eb02df9b7d731a2e99024b70a10a03e00572249225a5e88f894c4875`. It holds 184,765 files and 1,863,235,097 bytes. The capture took 316 seconds after three observations and retained PID 45538 across replay checks. Repo settled the staged Cargo lock through its offline registry and compiler-store lease. A separate exact placement replay confirmed the same digest and a ticket-private publication destination `20261216T075128695Z-52466-3mxosj`.

This cut includes the extracted tool-spawn package and native ledger prune, post-cut Windows run-record custody, the explicit fresh Go launcher-script dry-run branch, and the updated snapshot execution-scope text. The original source remains held by its separate authenticated process, and the first binary candidate is still pending.

## q0571dd terminal result

Producer `20261216T065039725Z-42009-0slbu7` terminated at 07:58:45 UTC with exit code 1 after 4,085.420 seconds. Its log contains 447 distinct Cargo package/target artifact keys before the outer CLI library failed. There is no `semio-private-frozen-release` bundle handoff. The final compiler errors were E0277 and E0061 at frozen `📚️library/🏗️build/🗂️queries/🦀️.rs:158`. The current-graph route called `native_graph::seal(root, args, &env, &signal)` while the exact sealer now requires the third argument `registry: &serde_json::Value` and the fifth cancellation argument. Inspection also found the same source mismatch in `d7ee2c92eb02` and the live checkout at 07:59 UTC. Evidence runs `20261216T075858314Z-64386-oqbi7b`, `20261216T075909497Z-65070-cl3gy9`, `20261216T075926441Z-65708-fpwynj`, and `20261216T075926441Z-65707-e8xfz4`.

The independent hold `20261216T071100421Z-75250-538sd2` was still active on `3e96b667587b` after the failed producer. It was left running. The no-global-change installer and startup proof have no valid candidate from this producer and were not invoked. The private procedure and retained installer driver remain available. Driver `install-8ic277an/tests` was linked from earlier cut `a7be83fc35a4`. Its current size is 2,135,200 bytes and SHA-256 `e66369fa42c404d1798695e11ef931b7b2f4763a9e8cb80804b486b327ba5a68`; observation `20261216T074850916Z-48419-zfzkmv`.

## Managed reuse for the corrected cut

The frozen producer calls the ordinary artifact owner with the physical manifest under the admitted cut and sets `sourceRoot`. It does not set `liveSourceOrigin`, which is the separate ordinary pinned-live mapping. In `📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts::withRepositoryCargoArtifactPlanOnceV1`, that leaves the original physically frozen manifest as the lane identity. The compiler owner `compilerProductKeyV1` hashes the caller workspace, manifest, mode, tool command, producer, pinned toolchain and exact arguments. A read-only independent implementation reproduced the full `q0571dd` product receipt `0571dd437981156fae382c973708822761d58eb10cad7d4957202224760a52f4`. Applying it to the uncorrected `d7ee2c92eb02` manifest gave independent product key `7dc2208009c7a0a6dfeac140ad5199b0953af7bc4fb7ef82ac539e2b6855d92b`. The corrected immutable cut will have its own lane ID. A retry of that exact cut returns to that lane. Its full product key and exclusive scope are verified by `acquireProductLaneV1`. Reusing q0571dd's directory as the corrected product would conflict with that receipt.

The complete release has no reuse receipt from q0571dd, and `seeded-lane::finish_seed` returns immediately when the whole outcome failed, so q0571dd did not publish the reusable closure seed. Individual valid units can still be reused by their normal unit-key and dependency checks across the cut boundary. The last read-only measurement found 561 distinct valid unit keys in q0571dd's output sidecars. Of those, 340 had a shared Rust unit cache receipt and all declared output objects were observed as regular CAS entries at the expected lengths. 286 of these keys had receipt writes during q0571dd. The earlier, independently computed intersection had 338 at 08:02 UTC. These are presence and size observations, not dependency or byte-digest revalidation against an as-yet-unseen corrected source cut. The normal receipt lookup decides actual hits. Preserve the active CAS and avoid manipulating either lane's product receipt, artifact timestamps or pinned source roots.

The existing private runner can hold and plan the corrected cut without compiling. The full direct CLI metadata preflight being prepared separately should precede production. For the actual one-job replay, keep `--run --language=en --jobs 1 --resume-cut <corrected-managed-cut> <exact-source-digest>` with the corrected independent holder remaining active. The admitted compiler-store path acquires the original product claim and checks physical host/image headroom, cold-growth forecast and already-booked peer reservations through `withCompilerWorkspaceViewV1` and `admitLaneGrowthV1`. At 08:03 UTC, statvfs reported 9.820 GiB host free and 9.130 GiB on the Rust mount. Those readings do not reserve space; the next managed run checks again. This audit acquired no compiler lane and did not release any existing hold or cache pin.

Evidence `20261216T080112074Z-68484-qp83bs`, `20261216T080138073Z-69228-tn0oyl`, `20261216T080216101Z-70304-r0s8ib`, `20261216T080205210Z-70057-idmy52`, `20261216T080343415Z-72714-ybc29q`, and `20261216T080330444Z-72409-hewfzm`.

Corrected capture `20261216T080140478Z-69334-903bsg` settled the lock within the snapshot and emitted held cut `eb2b9c99a67a`, full digest `eb2b9c99a67a2300397c73bb9e39e4c2883744dc4ff24dd4838e3d8bbbfab3c9`, holder 69343, 184,767 files and 1,863,249,027 logical bytes. Independent frozen source inspection found `native_graph::seal(root, args, registry, env, &signal)` at the previous failure line. Its computed release product key is `6849b323ff94880d43afd042a49521bdbee26cf50013fd1f45f79476f8b052a9`, lane `q6849b3`, absent before launch. The live full CLI metadata preflight passed in `20261216T080217019Z-70347-1lwozc`. This is source/signature qualification before the managed release. At 08:05 UTC host/Rust image free space was 10.144/10.009 GiB. Inspection runs `20261216T080508739Z-75117-o7nvwr` and `20261216T080530289Z-75522-l3cthd`.

The bounded backing census matched every regular image observed at home top level and within four levels of the checkout cache without descending into mounted file systems. DiskImages reported the active checkout `~/.lv.sparseimage` and seven attached cache fixed images. The checkout backing had 33,218,674,688 allocated bytes. The Rust backing had 9,044,410,368 allocated bytes. No observed regular backing lacked a current attachment. No backing, mount or existing run was changed. Evidence `20261216T080428282Z-74148-g9rdk1` and `20261216T080442557Z-74426-cb0wrz`.

## Corrected signed release and private qualification

Producer `20261216T080545506Z-75965-9owvh1` exited 0 at 08:49 UTC on lane `q6849b3`. It published `🗑️generated/fq-b0Z0hT/release` from held cut `eb2b9c99a67a2300397c73bb9e39e4c2883744dc4ff24dd4838e3d8bbbfab3c9`. The ordinary managed build produced both executables and bundled their frozen receipt. Independent full-byte verification in `20261216T084939431Z-48307-v8ijnr` reread the exact terminal producer handoff, the three output subjects and the retained older tester.

| Subject | Bytes | SHA-256 |
| --- | ---: | --- |
| Frontend | 74,912,544 | `79df10b8d0b659575077fce01582cb66e5225bc66c02379979416eed338931f8` |
| Dispatcher | 1,363,728 | `8720263493f3936a7b61b6046bf269d63868db8623bdbfbd699bb2195be26f25` |
| Frozen receipt | | `4f205137c6a77d23556052144e860d1f2751c470df5abed0d1d2ccc45d8e66d8` |

The isolated installer run starts with earlier-cut `a7be83fc35a4` tester `install-8ic277an/tests` and uses the new receipt-bound subjects. The exact corrected-cut installation artifacts name one dependency tuple with hash `506ac8cc54f113db`, schema validator `46f6f121e0d19dcd` and serde JSON `456b6909a53a04c5`; both metadata and link archive exist for each. Read-only inspection `20261216T082113987Z-2538-6t308d`. The prepared driver-only link began after the release producer exited.

The private installation and startup smoke passed in `20261216T084955645Z-48637-854gl9` using the earlier a7be83 tester. It refused a substituted receipt pin, interrupted on both sides of stable-file replacement, verified recovery and repeat activation, and compared help and version from the stable dispatcher against the immutable frontend. The Ajv-checked startup trace passed. Across 15 warm trials, the private installed dispatcher median was 20.076 ms and direct immutable frontend median was 13.384 ms. The private root was cleaned by its owner. No global installation was performed.

The lane's transient snapshot marker was no longer present when the exact tester's first preflight opened it after successful packaging. The proof refused safely before compiling in `20261216T085004795Z-48739-0dmli0`. The held source was still available. The ticket-only proof adapter now accepts the exact successful producer run and expected receipt. It reads the terminal compiler artifact row's frozen installation manifest and archive paths, verifies the held cut and receipt digests, and checks dependency archive bytes against their retained digest sidecars before linking. It leaves the lane marker alone. The negative probe using a substituted receipt failed before linking in `20261216T085147577Z-51232-embxyr`.

The exact q6849 driver grant was eventually admitted, but the lane had retired while it waited, so the proof exited before linking. Run `20261216T085151847Z-51345-zkwav1`. A bounded search found no intact matching archive pair in retained managed release directories and no independently published tester archive. The expected source hold was still active and the release bundle remained intact. The bundle contains only the two executables and the frozen receipt. Read-only check `20261216T085533115Z-56454-6ubhig`. The qualified q6849 private activation therefore remains an authenticated new executable smoke using the earlier tester. It does not carry an exact just-linked tester result.

The follow-on exact source `39c037a69e1d2031c562e82861fa7822e1ea33e7b670f9a96d95bbc63c54b0c8` was held by `20261216T085052202Z-49922-xdskfx`. Producer `20261216T085558709Z-56934-nyxp8y` is monitored separately. [The archive custody watcher](retain-installer-archives.ts) is already live in `20261216T085913382Z-60846-oe6fjh`. It waits for the matching Cargo installation metadata and both exact executable rows, then takes the existing exclusive product-lane claim, validates the requested source and product key, verifies archive digest sidecars and publishes the bounded tester dependency closure with Repo's verified artifact publisher. It waits for no compiler grant while collecting the closure and does not recreate a missing lane. The q6849 negative case in `20261216T085913382Z-60845-6pmfk2` refused promptly at the physically retired lane.

After a successful follow-on producer handoff, the exact tester preparation accepts the staged `ia-*/files` directory and the watcher-printed `--archive-evidence-sha256`, together with the terminal `--producer-run`, `--expected-source` and `--expected-receipt`. It verifies both the private publisher roster and the staged file hashes before using the exact archive tuple. Unrelated Cargo outputs, the installed global generation, and other ticket scratch are outside the archive set.

The follow-on is lane `q2c399d`, full key `2c399dfba3c99a9d916b1653c868d5d7e5d4d2a33417e97efa235c2336fd37f8`, independently matched to its product receipt in `20261216T090045174Z-62553-1to78b`. The current watcher is `20261216T090904436Z-73752-28rzd7`. Its previous waiting instances were superseded while they held no lane. The preliminary required dependency closure of the previous exact tuple in this lane contained 100 identities, including 19 backed by the pinned Rust target library directory, with 89,027,367 logical bytes of lane archives and no missing subjects. Run `20261216T090842414Z-73266-8jless`. A tiny independent publication check wrote and rechecked the expected owned private marker and byte digest before cleaning its sole fixture in `20261216T090350650Z-66629-wvbvww`. No follow-on archive or tester result exists until the watch crosses the corresponding producer boundary.

### Follow-on Retry and Archive Size

The `39c037a69e1d` build's first frontend attempt was stopped under aggregate Warden memory pressure. Retry 2 retained the installer and CLI libraries and emitted the dispatcher. The [pressure audit](frozen-frontend-warden-retry.md) records the exact alarm, retry admission regime, actual compiler flags, and policy coordinates for any later-cut experiment.

Independent read-only closure census `20261216T101517162Z-31724-nboj20` used the current product lane's terminal installer Cargo row after the retry. It resolved 100 dependency identities, 19 through the pinned sysroot and 404 staged members including sidecars. The members totaled 90,579,270 logical bytes and the longest proposed staging path was 221 UTF-16 code units. This is sizing evidence. The owner watcher still waits for the frontend before claiming, hashing, and copying the closure.

### Follow-on Signed Release and Private Installation

Producer `20261216T085558709Z-56934-nyxp8y` finished with exit 0 on retry 2 and emitted the signed bundle in `🗑️generated/fq-dZgE6v/release`. Its source is `39c037a69e1d2031c562e82861fa7822e1ea33e7b670f9a96d95bbc63c54b0c8`. Independent file and terminal-receipt verification ran as `20261216T102923394Z-68589-gttryy`.

| Member | Bytes | SHA-256 |
| --- | ---: | --- |
| Frontend | 74,929,632 | `714f8e78954b131a0cdf0e3a7ce3ea1f3c085531c8928e13e07d325a72f151ef` |
| Dispatcher | 1,363,728 | `8720263493f3936a7b61b6046bf269d63868db8623bdbfbd699bb2195be26f25` |
| Release receipt | | `f3333d246d9e0fd4105f9ac945615152293b562497516adbb6e1200dee8380d6` |

The isolated private installer proof `20261216T102933109Z-68778-fq9gqa` used the retained earlier `a7be83fc35a4` test executable with the exact current q4 release bytes. It finished with exit 0 after both interruption points, repeat activation, receipt binding and actual dispatcher-to-frontend help trace. Across 15 warm trials, the dispatcher median was 24.827 ms and the direct immutable frontend median was 15.796 ms. The measured trace transition was 9.910 ms. Private installer scratch was released by its owner. No global installation changed. The separately owned public suite `20261216T085606295Z-57158-m1zaio` and comparative listing `20261216T085624742Z-57563-gpc6iu` passed.

The first installer archive watcher took the exact product claim when both Cargo executable rows were visible. The generic publication source-set law refused the schema validator metadata file because it had two hardlinks, and the watcher removed its own failed scratch and released its claim. The ticket-only watcher now privately copies hardlinked sources with a no-follow descriptor, bounded read, matching before/after identity and expected SHA-256 before invoking the existing publisher. Its rerun `20261216T102903167Z-68065-38jmw9` observed that the canonical lane had already retired and exited before claiming or writing. The new hardlink-copy branch therefore has no positive execution evidence from q4.

The exact q4 canonical lookup row for `semio_framework_repo_installation` binds unit action key `1f8c5635f40e294e0fd71cf049bd94452fbee0e0eb7a6c08006f6d800000718c` to product lane `q2c399d`. Its managed cache entry still names metadata, link archive and `.semio-deps` objects. All three authenticated user CAS objects were present and their file hashes matched the entry in `20261216T103201015Z-71940-emsu2b`. This was a partial positive result. The terminal installation metadata enumerates the exact framework hash, schema validator and serde JSON unit closure along with compiler stable version hashes. The corresponding canonical cache action entries for all three direct dependencies were physically absent. Exact checks `20261216T103352474Z-74132-xod44e` and `20261216T103408834Z-74427-txvkqo` also found the capacity-eviction records for both serde JSON and both schema validator keys, one framework-hash key, and the serde derive key. CAS presence of the root objects cannot qualify the missing dependency attachment. No exact q4 driver was linked, no retired lane was rebuilt or reconstructed, and the q4 bundle remains covered by the earlier-driver private test.

This concluded my q4 source consumption. The shared qualification owner coordinated holder retirement. Read-only run `20261216T103539329Z-76159-xh8m1g` confirmed holder `20261216T085052202Z-49922-xdskfx` was terminal with interruption status 130 after both the signed release and private installer had finished successfully.
