# Replication and plugin replay source recovery

Run `20261229T131550694Z-97226-7f0s1y` captured `e0487d938ebeef8c406abcad99246a7b586b942e19ea798275e62e4606183b17` and refused the missing `prepared_header` in the replication atomic-group source closure. All three SPR wire-identity bindings and the recovered Store replay files were verified in that cut. The same check showed the WFC3D editor manifest had reverted to its older hash and was missing the direct panel dependency.

The parent replication `🧩️atomic-group.rs` matched live, cut and g1-m18 at SHA-256 `ef077649c8dd7c6834cf36a3b85efe7c2f4676785ab35fbe58516babbb6695a5`. Three absent authored files were exclusively created after checking the peer read's target, byte lengths and SHA-256 digests (run `20261229T132122127Z-13064-p6v2cp`). A wider check also identified the genuinely absent plugin replay-ingress owner alongside a missing test fixture. Its declaration and the separate strict-witness test parent matched g1-m18 exactly. The owner and its three associated files were exclusively created in `20261229T132240219Z-14230-gz32lv`.

| Newly restored file | SHA-256 |
| --- | --- |
| `prepared-header.rs` | `0e9c4d73cf9bc233fa832a5c9a6797da0aab1193582492f370328af70954280f` |
| `prepared-header.json` | `2f2833be84890b183d2d1a64271394f1c3ffd93abc1407076086f691b25dc76e` |
| `verified-source.json` | `1eef0160daa219c06dd666f1230982d535ec336d5092b03b98af9603cd320873` |
| `replay-ingress.rs` | `627b0013c2244cdf1c7e16e3d0e9760630a3179cbfce4170f90e5a76de1f452d` |
| `replay-ingress-test.rs` | `d73a87702a71eb058ac18ffd4d92536d15f5018f64deff558a2f8f7703b65252` |
| `replay-ingress.json` | `c972ff020a4c740991ca3b46c1f6ef3960d9e135a4eff27da2e518c90acaa8fb` |
| `strict-witness.json` | `5b1e5cc914487e010d28e6377bc922371e1bd0219adfdfae0831301a362ebd97` |

The previous source cut failed the independent TOML/SQLite WFC3D panel check (`20261229T132011287Z-11889-90drib`). The direct dependency was reapplied without replacing other manifest text, yielding the same earlier verified SHA-256 `b3c98f682b193ee0853e582e485e80682f441d0bfe2a4895b62ef75180527340`. It passed in `20261229T132026963Z-12103-v2lf1c` and again immediately before the retry (`20261229T132249044Z-14355-mkn7ua`).

A wider literal path scan surfaced apparent Flow gaps. Direct verification using Rust's enclosing inline module directories found all ten Flow source files match the live worktree in the held cut. Those files needed no recovery. See [the Flow cut audit](wfc-flow-cutoff-audit.md).

The next native retry is tracked in `🗑️generated/native-wfc-release-dec29-prepared-header.log`. Exact Rust compilation and a new site candidate remain pending. The Pages checkout and the earlier Grid2D proof were checked separately in `20261229T131658314Z-2203-hmcfwf`.

## Derived replay relocation

Run `20261229T132249010Z-14354-2u21q5` captured `f2f68c6fda3c` with the prepared header, all plugin replay files, SPR fix, WFC3D panel and previous editor repairs. The held bytes matched live for the 18 checked paths (`20261229T132544135Z-25858-uk2n8o`). The Hub workspace lock includes the WFC3D panel dependency. The standalone WFC3D package lock still needs its ordinary Cargo refresh (`20261229T132558235Z-26811-e8acss`).

The cut stopped during source admission on the relocated `replay_probe` declared in `⚙️engine/🔭️derived-replay/🦀️.rs`. It is a different owner from the earlier engine-lifted probe. The peer declaration matched the held and live owner at SHA-256 `7e587560f9a5331009f7e2e558a747c038b2680d9dcdab4e1f4be515d3021076`. The two absent authored files were digest-checked and exclusively created in `20261229T132843096Z-30860-vkufin`.

- `🔏️replay-probe/🦀️.rs` held peer SHA-256 `d90932f152f9431940dcd5194ac69820798ed53ef019c67a5bbd8a9926362634`.
- `🔏️replay-probe/🏭️factory/🦀️.rs` held peer SHA-256 `1277d1d91b369faddac67b65048ee4d32091dcaddbed601af8c71b593768bd20`.

All 1,311 explicit Store source paths and literal includes now resolve live (`20261229T132849713Z-30952-owxa7v`). The next sealed retry is in `🗑️generated/native-wfc-release-dec29-derived-probe.log`.

Focused `repo limits` on all three recovered production owners checked four files and three compile units, with zero over-limit findings (run output retained in `🗑️generated/native-dec29-recovered-source-limits.log`). The plugin envelope test owner was the only near-limit result at 226,263 of 262,144 physical source bytes. The retry's 2,048 MB reservation is queued through the normal native capacity ledger.

## SPR archive coverage wire

Run `20261229T132849760Z-30951-1lfblr` captured `e9a70acbdd497365f075dc5a027d69a65b60696db43efdc136d1418673450f20`. Its source gate passed the relocated probe and stopped at another absent production module, `replay_coverage_wire` in the SPR archive. The held and live archive parent matched g1-m18 at SHA-256 `6796f7b1a5877ac8a19d1322e8cd3bea2797aaa97f85737edaf619097c5c6251`. The held WFC3D manifest, relocated probe and other production source repairs matched live, and the recovered `verified-source.json` test fixture was present in the cut.

Restoration run `20261229T133551837Z-51791-4ay6o8` verified both authored parents and created only the five missing files. The archive module is `0959b229bee9ea1727cc24fe1f899008afc471f00a39f55221abeb9b0a0e29ca` and its attached test is `881d34569ac5f22a732e9adf93ca6756af369a9f7b2120d4badaefa8038ac19e`. The shared vector fixture is `4024338181a89be232e4b085780be5d4d076df957989f286e3afe37e2f8ea955`. The independent SQLite check confirmed all 17 wire vectors decode to the same bytes as Python and found all five distinct history coverage cases (`20261229T133637496Z-54291-l37ym4`). Rust execution remains pending.

The next normal local release attempt is `20261229T133557826Z-51882-z4w82n`. Its current output is `🗑️generated/native-wfc-release-dec29-coverage-wire.log`.

Run `20261229T133557826Z-51882-z4w82n` captured `c55b575efc8592ba28a02be8618cbd7d50423c897c96afa8566e5a402bfacee7`. The held archive wire, vectors, derived probe, WFC3D app, WFC2D V1 and trace export match live and the expected source digests (`20261229T134050256Z-70966-d0f2k2`). All 548 host units passed native source admission. Host Cargo compilation is active. The focused archive wire and history coverage limits check reported zero over-limit findings.

## Replay probe payload bound after compilation

The coverage-wire run emitted 519 host compiler artifacts. The SPR crate, Store backbone and Store text I/O worker were compiled, with the latter two verified in `20261229T134702557Z-450-r3mzmi`. The Store derived-replay compiler then found two stale references to `semio_os_spr::ids::EDIT_MAXIMUM_BYTES`.

Both replay-probe owners now use the public `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES`. The replication binary transport defines that constant directly from the same existing 64 MiB edit limit, and SPR already exports it. Admission and comparison use the same bound as before. The independent binding and SQLite bound probe fails on the previous held cut (`20261229T134838913Z-4174-mf8pa9`) and passes on live (`20261229T134853187Z-4367-dkar3x`).

The next sealed native run is tracked in `🗑️generated/native-wfc-release-dec29-probe-payload.log`.
