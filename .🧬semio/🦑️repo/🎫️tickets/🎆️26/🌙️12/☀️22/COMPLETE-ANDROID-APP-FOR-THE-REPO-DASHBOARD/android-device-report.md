# 📱️ Android device run, 2026-12-22

## Result

| Item | State |
| --- | --- |
| Unit tests | 152 run, 0 failures, 6 skipped (they need a live server) |
| Live tests on the JVM against the real gateway (`fleet.live.LiveTest`) | 6 of 6 pass |
| APKs | debug and androidTest built from a copy identical to the live tree; a build leaves nothing in the source tree |
| Instrumented tests without the tour and TLS | 32 counted, 0 failures; 2 of them (draft, real server) only run in their own steps below |
| Certificate trust (`fleet.live.TlsTest`) | 2 of 2 pass |
| Draft kept across process death | write and read pass |
| Screenshot tour of every destination, final app | 10 of 10 variants pass: font 1.0 in en and de, dark and light, portrait and landscape; font 2.0 in en light portrait and de dark portrait. The other six font 2.0 variants were taken before the last fixes. Pictures reviewed by sampling |
| Real device test server (`fleet.live.DeviceServerTest`, port 7821) | both phases pass |
| `lintDebug` | not run: `graphics-shapes-desktop:1.0.1` is not cached and nothing may be downloaded |

The pictures were deleted with the generated folder when the ticket closed; step 2 below makes them again.

## Against the real device test server

`android-device-server.py` puts a relay between the device and the server, removes the adb reverse and cuts every
connection when the test asks for it, and ends the app process between the two phases.

| Passed | |
| --- | --- |
| Connect | a wrong token is refused with a message; address and token connect |
| Tasks | start a harmless command, live output, typed input, stop, restart, list |
| Connection loss | "Connection lost" shows, the app recovers, input typed meanwhile never arrives, no second task |
| Files | read, edit, save; provoked conflict overwrites nothing; compare, keep mine, save |
| Work and settings | tickets, goals, a dashboard preference change |
| Process death | reopens connected; the unsaved draft is restored and not saved by itself |

Changing requests seen by the relay: 1 preview, 1 start, 4 inputs, 4 task actions, 4 saves (3 by the app, 1 the test's
outside edit), 1 preference change: nothing was sent twice. A stopped and a killed task read "Stopped".

Not covered on the device against this server: viewer and operator roles (covered by `LiveTest` and `FlowTest`), ticket
commands beyond their confirmation, fleet data. A program that catches the stop signal and exits with its own code reads
"Failed", since the daemon reports only the code.

## Certificate trust

`TlsTest` counts every Authorization header that reaches its servers. No token leaves before consent to an unknown
certificate, none after the certificate changed (inside an open session and from the saved console), the old pin stays
until the console is removed and added again, and plain http beyond the device is refused.

## Test device and the Play image

The device is our own AVD `semio_fleet` under `.cache/b/t/m/native/avd` on port 5580, started headless with `-wipe-data`.
It uses `system-images;android-37.0;google_apis_playstore;arm64-v8a`, the only image installed. A freshly wiped device of
this image accepts adb commands. The user's `Medium_Phone_API_37.0` asks to confirm the adb key on its own screen; it was
left unchanged and its dialog was not touched. No image or tool was downloaded.

Memory guard: `android-device-run.sh` starts the device only with at least 50 % free memory and stops it at 36 %. One
attempt on a freshly booted device sometimes ends with `error: device offline`; the retry passes.

## Run

1. `sh android-build.sh testDebugUnitTest assembleDebug assembleDebugAndroidTest`
2. `SKIP_BUILD=1 KEEP=1 sh android-device-run.sh` (`SHOWCASE=1` adds `tests/showcase.json` to the fixture console)
3. `python3 -I android-device-server.py` with the device still running (`SEMIO_DEVICE_BINARY` names the server executable)

## Fixed after looking at the device

- Fleet: graph fit, unknown ages, percent units of the shared fixture, chart points inside the plot and isolated dots,
  series told apart by colour, dash and marker, one scrollable series selector below the chart, topology lines between the
  cards, snapshot rows shown in full, no empty "Machines n/n" row.
- Large text (font 2.0): button rows of one height that never break inside a word, stacked values and badges, one pane,
  scrollable graphs, the selected section tab scrolls into view without scrolling the page.
- Wording in English and German: ages inside sentences, machine state, memory, agent activity, background service, filter
  reset, discovery phases.
- Terminal: every ANSI colour keeps a contrast of 4.5 on both themes.
- Files and editor: doubled lines, back arrow, conflict sheet padding, inset.
- Parity with the terminal dashboard: `status=` and `worker=` search tokens, requested worker of a test, ticket row menu
  with command search and close or reopen.

## Build from the live tree, 2026-12-22 09:37

- `android-build.sh assembleDebug testDebugUnitTest`: BUILD SUCCESSFUL, new `app-debug.apk` (16,331,164 bytes), 152 unit tests, 0 failed, 6 skipped. The test results came from the Gradle cache because no input had changed since the last full run.
- `repo run @semio-tech/repo-dashboard-mobile:build-android`: failed at 09:35 before the app script started. The graph execution opens the rust cache partition for every task, and the degraded-image error is not caught (blocker `g1-m03-379`). It needs about 42.8 GiB free on this volume.

## Build folder, 2026-12-22 10:07

- The build output was in `.cache/b/p/m`, the mount point of the products disk image, and kept that image from attaching. It is removed.
- The builds now have their own declared cache area `mobile` (`.cache/mobile`, 512 MiB, collected after 30 unused days). The path has to be ASCII: Gradle cannot use a working directory with emoji.
- `android-build.sh --no-daemon assembleDebug testDebugUnitTest` in the new folder: BUILD SUCCESSFUL, test results from the cache. Ledger, law, home, model and machine budget tests pass (18, 8, 3, 3, 16), `android.test.ts` 8 of 8.
- Known and not from this ticket: the native law test reports the stray folder `🧰️framework/.cache` (a task log from 07:02).

## Open point

The official target `build-android` has not run successfully. It needs the installed fix for `g1-m03-379` and the Nx tool packages in `.cache/b/t/m/nx`; the control plane session reports that at least 28 of them are not stored locally, and downloading them needs the user's approval. Afterwards run `repo --language=en run @semio-tech/repo-dashboard-mobile:build-android`.

## Second round, 2026-12-22 from 14:15

Changes after a new parity and robustness audit:

- Android 17 guards the local network with the runtime permission `ACCESS_LOCAL_NETWORK` (API 37, checked in the installed SDK). The app targeted 37 without declaring it. All device tests had used the loopback address, so they could not show it. The app now declares it, asks before the first connection beyond this device, and names the missing permission when a console is unreachable.
- Background notifications: `watch/Watcher.kt`, a foreground service that is off until it is turned on.
- Sending a prompt to an agent asks first.
- Network changes close and reopen streams at once. Before, a dead stream could wait for its 45 s read timeout.
- A rejected token (401) ends the task stream. Other refusals are still retried.
- Run lookup by id: gateway route `GET /api/plane/run`, app screen `Destination.Run`. It was the only real parity gap; window splitting and docking of the terminal have no counterpart on a phone.

Results so far:

| Check | Result |
| --- | --- |
| Kotlin unit tests | 165, 0 failed, 6 skipped (they need a live server) |
| Gateway contract, `bun test` (reported by the implementing agent) | 22 pass |
| Rust tests of the run lookup (run by the control plane session, 16:17) | 53 passed, 0 failed: gateway 14, web 7, run record 32. The terminal's own test of the changed line passed at about 17:30. In the same round 6 of 170 tests of `terminal-laws` failed (task start, stop, task rows); no cause in this ticket's changes was found by reading, the control plane session examines them |
| Device tests, 15:09 | TLS 2 of 2; suite 37 run, 1 failed (`FlowTest.connectLaunchTypeRotateAndReturn`). Watcher, local network permission, prompt confirmation and run lookup passed |
| The failing journey alone | 3 of 4 passed, then it failed again in the first repeat with more output |

### The unsteady journey

It failed at two places, both a tap right after typing. In the repeat the confirmation of a start was gone and the console had received no `POST /api/commands/start`. The likely cause, read from the code and not yet proven on the device: the keyboard slides away and moves the sheet, the tap lands beside it, and a tap beside a sheet closed it without a word.

Changed: a sheet puts the keyboard away when it opens; a confirmation closes only by its buttons or the back gesture; the test taps once the button has stopped moving. `android-device-repeat.sh` repeats one device test and prints the screen and the console requests of a failure.

Result after the change: the journey passed 10 of 10 repeats (one more attempt was interrupted without a result) and passed in both later runs of the whole suite.

### Large files

At 16:54 `EditorTest.rendersOnlyTheVisibleLinesOfALargeFile` missed its one second limit. The app split and measured every line on the main thread. `DocumentModel` now does that in the background; the test waits up to 20 s.

### Last run, 16:55 to 17:24

| Check | Result |
| --- | --- |
| Whole suite | 41 of 41 |
| TLS | 2 of 2 |
| Draft survives the end of the process | 2 of 2 steps |
| Screenshot tour, every page | English portrait, dark and light: passed |
| Screenshot tour, changed pages only | German landscape light, German portrait light at double text size: passed |

Not done in this round: every page in German dark portrait (Android returned no screenshot once, then a time limit of the script), English landscape. The first round had covered all ten variants, without the new page and texts. The run page is photographed before a lookup; the result is checked by `FlowTest.aRunIsLookedUpByTheIdOfItsTask`.
After the last suite only `TourTest` changed (it asks again when Android returns no screenshot).

## Lint, release and live app, 17:40 to 18:05

The user allowed the downloads in chat. 158 MB went into the Gradle cache.

- Versions: Gradle 9.9.4, Android plugin 9.5.3, Kotlin 2.5.0 and every library in `libs.versions.toml` are the newest stable versions, checked against Google Maven, Maven Central and gradle.org. Java stays at 21 (LTS), its newest patch.
- Lint: 2 errors and 13 other findings fixed, 0 errors left, 19 warnings left (style, texts, and notes on code that is meant that way, such as the certificate pinning).
- From the findings: app data is excluded from phone-to-phone transfer, a store bundle keeps both languages.
- `assembleRelease` works: 8.6 MB, unsigned. Release for others needs a signing key of the user.
- Device tests on this version: suite 41 of 41, TLS, draft over the end of the process.
- The official target through Nx is dropped: the control plane session is changing `repo` to work without Nx.
- `android-live.sh` opens the app in an emulator window with a demo console on port 7821 and passes port 7820 on to this Mac.

## Against the real fleet, 2026-12-22 23:30 to 2026-12-23 00:20

The app was connected to a console that serves the real workspace and the real fleet store (`fleet-live-server.sh`, port 7823). That console refuses every changing request and starts or stops no daemon.

| Area | Seen with real data |
| --- | --- |
| Fleet | 23 machines, 17 to 18 reporting, 23 outlets, mesh, history, accounts, events, store snapshot, one machine in detail |
| Commands | 17,950, of which 11,004 listed; search answers within seconds |
| Work | 4,027 tickets, 202 goals, 103 to 124 claims with 3 conflicts, agents, blockers |
| Code | 23 workers, 5,876 packages, dependencies, 97 builds, 2,054 health records, timings |
| Files | the workspace root and `README.md` in the editor; links such as `CLAUDE.md` are left out by the file service |
| Settings | app settings, dashboard preferences, diagnostics |

The main pages were looked at in English and German. App memory stayed between 129 and 210 MB, without a crash.

Faults the demo data had hidden, all corrected:

- `/api/fleet` and `/api/plane` need `language`; the app left it out and the store view stayed empty.
- The app could not connect while the task service did not answer.
- A task service of another protocol was shown as "not running". It is now answered with 409 `protocol` and shown with "Restart daemon".
- `shutdown` reported success when an outdated daemon only hung up. It now repeats the request until none listens.
- Ticket commands filled the top level of the command list; they now stand under "tickets".
- A worker line without a project had an empty gap; it now names the tool.

Tests of this state: device suite 41, TLS 2, draft 2, `FleetLiveTest` 3 (real store, before the last server build), `LiveTest` 6 (isolated server with changes), gateway `behaviour` 3. All pass.

### Not verified

- Changes on the real fleet from the app (start or stop a task, save a file, change a ticket). They were only run against the isolated server. The daemon of this machine (protocol 6, started 2026-12-22 01:59) must be restarted first.
- Changes on other machines: no peer console is set up, so all of them report `controllable: false`.
- A physical phone.

### Speed

The console now sends finished replies of 1 KB and more as gzip to clients that accept it (`🌐️web/🗜️compression`, on the first-party deflate codec). Android asks for it and unpacks it by itself. Measured on the real workspace, 2026-12-23 03:25:

| Reply | Plain | gzip |
| --- | --- | --- |
| commands | 11.80 MB | 0.95 MB |
| codebase | 7.95 MB | 0.66 MB |
| work | 1.26 MB | 0.23 MB |
| state | 69 KB | 19 KB |
| fleet store view | 44 KB | 14 KB |

This device server is a debug build: packing the commands took about 1 s longer than sending them plain over loopback. In the app, commands appeared after 7.7 s, work after 6.6 s, packages after 4.4 s, the overview after 8.5 s, just after a cold start of the emulator on a busy machine.

Tests: 8 unit tests of the web crate (packed texts read by `flate2`) and 2 network tests pass. The installed `repo` 76ac3d32aa66 does not contain the compression yet.

Still open: `/api/fleet` takes 2 to 12 s to compute, and the work page is read again every 5 s even when nothing changed.

## Where the console spends its time (23 December, from 07:20)

Measured with `sample` on the console binary built at 03:21, on a busy machine (load 28 to 116), so durations are upper bounds.

- **Processor time while idle:** about 14 % of one core with no client (6.4 s in 45 s). Nearly all of it was the host observer, which replayed the whole blocker log with its SHA-256 checksums on each pass. The blocker store has kept the replayed log until a file changes since 05:02, so binaries built later should not show this. Not measured again yet.
- **Waiting time:** the work, fleet and machine views read many small records from the fleet store, which is a network folder (NFS). Most sampled time was spent waiting in `open`, not computing.
- **Repeated work replies:** in 3 of 5 repeated reads of `/api/plane` only `atMs` differed; in the other 2 the claims differed as well. Leaving out unchanged replies would save most of the 0.23 MB (1.26 MB unpacked) that the app reads and decodes every 5 s. `/api/state` and `/api/fleet` differed on every read.
- **Emulator:** it grew from 2 GB to 8.4 GB within four hours; close it after each use.

## Unchanged replies

The console marks finished replies of 1 KB and more with an `ETag` over their content and answers a repeated read with 304 and no body while the content is the same. `/api/plane` no longer carries its own time, which made every reply differ. The work page keeps its last reply and sends the mark back.

- Console: 26 of 26 tests of `console-web` and `console-gateway` pass, including one over a real socket (same content 304, changed content 200).
- App: 170 unit tests, 0 failures, 9 skipped because they need a running console; a new one covers the kept reply.
- Real fleet data, console built at 07:51: eight reads of the work page sent 224 KB, 224 KB and then six times 0 bytes.
- Idle processor use of the same console: 1.9 % of one core (before: about 14 %).
- The same reads took 3.5 to 13 s, because each waited for the claim journals on the network store. Since 09:02 a reply carries the last read of the journals (at most 30 s old) when a new one takes longer than 0.4 s, and the new one goes on in the background. Measured with a console of 09:02 on the real store: first read 14.5 s, the next seven 0.46 to 0.48 s and 0 bytes each; idle 1.3 % of a core. 28 of 28 console tests pass.
- Installed: version 29228f6a (09:01) contains the packed and unchanged replies, but not yet the background read of the journals.
- Still slow: the first work page after the console starts, and `/api/fleet`.
- Not yet done: the new app against this console on the device.

## Errors in the app's language

Since 11:56 on 23 December the console words every coded error in English and German (`fault.en`, `fault.de`); its `error` text holds both unless the console was started in one language. The app now shows the sentence in its own language and falls back to `error` for errors without `fault`. The copyable diagnostics report keeps `error` as it was sent. `tests/gateway.json` has a row for it and `ContractTest` checks both languages.

Console tests on the live tree with the outcome packages, 23 December 12:24: 30 of 30 passed (gateway 18, web 12). The app part is not built or tested yet.

## The fleet page answers from its last read

`/api/fleet` read the shared store inside each request, and a second request at the same time started with an empty reader. Each view (range, columns, machine) now keeps its reader and last snapshot; a reply waits 400 ms for a new read and otherwise carries the last one if it is younger than 30 s. Console tests: 31 of 31 passed.

Measured on the real store before the change (23 December, during an install): first read 15.9 s; six repeats 2.9 to 12.6 s; two at once 9.9 and 10.1 s; another range 5.0 and 10.1 s. The new console is not measured yet.

After the change, same real store: first read 9.2 s; six repeats 0.41 to 0.42 s; two at once 0.42 s each; another range 1.98 s, then 0.42 s.

## The new app on the real fleet, 23 December 13:20

Gradle: 170 of 170 unit tests, none skipped, with LiveTest (6, throwaway workspace) and FleetLiveTest (3, real store, read-only). In the emulator against the read-only console of this workspace: overview with 23 machines about 4 s after opening the page, figures changing about every 10 s, tickets, claims with conflicts, workers and files shown; no crash. The refused task service (protocol 6 against 7) is described in English only and, after switching, in German only.

Found: the long German action beside that notice squeezed the text and cut its end. `Notice` now puts an action below the text when it needs more than a third of the width (`NoticeTest`). Not built yet.

Built and checked on 23 December 13:57: 161 of 170 unit tests passed and the 9 live tests were skipped (they passed at 13:19); `NoticeTest` and `OverlayTest` 6 of 6 on the device. The German notice uses the full width with its action below.
