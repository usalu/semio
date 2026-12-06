# Dashboard Release Latency and Paged Task Navigation

## Frozen subjects

The macOS release executable is optimized Repo 3fa9b61f6682eced65c581689900125ff4a78bd9b5f89ac8ebe49b8fe6af04a6. The separately linked standalone is development-profile semio 40e5bc9fe67741ca1046468a178e08d97f1318955292d7ef415c00cc73559a0f. Their build receipts name the same 5aaddb279f60a01364c063893b4b455ab84e03ce0700f27bf065a652d5ed2ce9 Source. The standalone receipt records 708 selected materials and 242 compiler artifacts, including 207 local artifacts. The independently sealed 99f03212fd14da120e661e32aa2e55933a9f14b6646dc5cb95f3bb9c674f8458 supplies the benchmark suite. The runner verified all 11 authoring and runtime fixture files against its complete snapshot rows before compilation and throughout the series, including the project manifest, script and its sibling module. It also checked the exact dashboard, Repo, compiler, Bun and four directly linked test libraries. The test executable SHA-256 for both series is 574b33caeb28c2550f8f4f49d2641282da5b7e2c40f0d5dc2d993e12ae0d6507.

The controlled headless PTY uses portable-pty and vt100 to send terminal keys and parse visible frames. Every repetition starts with distinct private workspace and daemon state. EN runs first, followed by DE. OS file caches, build activity and other host load were shared. These numbers measure process startup and rendered input response on that host. Fleet data are a retained local snapshot of 384 workers alongside 128 real journal records. Keyboard launch executes the pinned Bun fixture, then shows its output, sends Stop, filters the exact session, and verifies its terminal receipt. Repo release identity is separately exercised through the real version entrypoint. The prior version-and-hold fixture also exercised its task launch, disconnection, reconnect, Stop and exit 130. [Earlier real Repo lifecycle proof](dashboard-5aadd-keyboard-qualification.md)

## Repeated performance

Both frozen-subject series completed 12 repetitions per language. Milliseconds are median and nearest-rank p95. With 12 observations p95 is the observed maximum. The Fleet series uses the maintained 125 ms bound for navigation and launcher input. The preference series reads 32,000 journal events and checks the maintained 650 ms publisher-lock progress and Escape bounds. It also checks resumption and the newly published language and key prefix.

| Fleet journey | EN p50 / p95 | DE p50 / p95 |
| --- | ---: | ---: |
| First interactive frame | 14.10 / 93.23 | 13.41 / 28.60 |
| First retained Tasks frame | 64.28 / 103.78 | 61.60 / 116.37 |
| First usable Fleet frame after opening | 113.38 / 410.88 | 105.73 / 159.53 |
| Task cursor burst and End | 21.35 / 22.84 | 21.59 / 24.02 |
| Task Home | 20.36 / 23.54 | 18.38 / 22.58 |
| Fleet cursor burst and End | 19.68 / 25.24 | 18.82 / 22.56 |
| Fleet Home | 15.03 / 20.46 | 16.59 / 20.86 |
| Launcher chord to frame | 0.47 / 1.00 | 0.49 / 0.98 |
| Launch to fixture output and running receipt | 155.02 / 565.34 | 155.54 / 469.51 |
| Stop to terminal receipt | 97.44 / 112.61 | 98.66 / 102.79 |

| Preference journey | EN p50 / p95 | DE p50 / p95 |
| --- | ---: | ---: |
| First useful frame | 97.06 / 251.65 | 93.19 / 102.30 |
| First progress frame with journal locked | 49.15 / 53.07 | 48.83 / 56.48 |
| Progress through release to useful frame | 115.03 / 240.71 | 114.51 / 290.75 |

The full Fleet series reported one earlier independent German timeout before the passing repeated series. EN finished normally. The German view rendered archive row 047 after End, then did not navigate to row 127 as the remaining pages arrived. One frame contains 16 sessions. The deterministic Rust fixture reproduced the same error with two rows per page. A second red fixture showed an outstanding End would override earlier position after Escape cleared the current filter.

## Cursor fix

The Overview pane carries End through the current paged snapshot. Each added page repaints at the last available row. The final page, including an empty final page, settles the request. Manual navigation, pointer selection, row activation, filter changes or closure, pane replacement, and disconnection clear the pending selection. Later snapshot or task updates preserve the established row. Five language-neutral vectors have an independent Python ordered-set oracle and run against the native terminal in both languages.

## Fixed candidate and remaining release evidence

The final development standalone is f240197df7ac32472d51a7fd587cf29100eb11785e6dd41f42c355064d9fa5e7, with the five live material hashes verified before and after the link and the PTY run. Its selected roster digest is 9d582c8b6406034a0e507f7bd054e350efcf7632e0ac9eeff78ea149c6df57e2. The complete native terminal-laws suite passed 125 with one existing ignored test. The changed terminal unit measured seven files, 217,634 bytes and 3,485 active lines for macOS, arm64 Linux and Windows MSVC under the target-specific source audit, within the 32-file, 262,144-byte and 4,000-line boundary.

The same standalone then passed all 12 English and 12 German Fleet journeys from the same hashed driver and fixture. The largest timed navigation and launcher input was 22.88 ms EN and 23.55 ms DE. The first-interactive median was 11.98 ms EN and 11.40 ms DE. The maxima were 530.42 ms EN and 80.70 ms DE. The first retained Tasks medians were 65.18/56.89 ms EN/DE. First-Fleet medians were 95.40/85.33 ms. The candidate ran later on the shared host with one-minute load average 7.96–8.95 at the endpoints, compared with 5.99–7.19 for the previous Fleet series. These unpaired observations give a measured input gate and expose a startup tail. They do not establish an overall startup speedup.

The fixed standalone used live material witnesses and a development profile. The release executable in this run remained the independently verified 5aadd Repo. The optimized standalone pairing still requires a shared release Source, followed by exact Linux and Windows terminal verification. The local repeated run covers a live fixture task, its visible output, Stop and its terminal receipt. A genuinely queued cancellation, durable receipt replay across daemon restart, and a healthy enrolled remote worker remain separate release checks.

The fixture project manifest SHA-256 is f4a513e478b9e2623c0c5d58b0925066692869911a1711e49350905ec78bab1b. The script entry SHA-256 is faf8fd34cf7c8e62ce915f1c5060e0089d2c3a4cef0fb039b6a778b8a0cb7e7a, and its imported module SHA-256 is 5930d83273cf3f7b418d8c7313afa1d0d6e3fb36e6d7eadf7f73295413decd70.

## Reproduction

Run the ticket's [headless gate](verify-dashboard-release-latency.py) through ordinary Repo capacity with 768 MiB and one CPU. Its argument set takes the sealed fixture source and full digest, exact Repo and its release receipt, standalone source receipt, recorded test dependency hashes, pinned Rust compiler and Bun, and a private receipt path. The default runs the Fleet journey 12 times. Use the preferences scenario for the locked journal startup path. An explicit development comparison requires a selected-material witness checked before and after the benchmark. The gate refuses both a mismatched release pairing in its normal mode and a wrong sealed rows checksum before compilation.

The [timing vectors](dashboard-release-latency-vectors.json), [paging oracle](verify-dashboard-session-page-oracle.py), [candidate freezer](freeze-dashboard-session-page-candidate.py) and [five tracked material paths](dashboard-session-page-materials.txt) remain as reproducible inputs. Benchmark details and hashes are in the ticket generated routes under dashboard-release-fleet.json, dashboard-release-preferences.json and dashboard-session-page-final-fleet.json. The initial flaky journey is retained separately as dashboard-latency-first-repeat-red.log.

