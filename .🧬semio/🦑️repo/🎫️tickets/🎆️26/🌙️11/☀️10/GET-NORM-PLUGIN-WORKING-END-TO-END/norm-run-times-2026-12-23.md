# Norm run times, 23 December

Made with `python3 -I run-evaluation.py p871e8 <run id>…` (read only). "Fleet" = units this run offloaded successfully; "here" = compiled on this machine.

| Run | State of the lane | Wall | Last unit compiled after | Hits (local, remote) | Compiled (fleet, here) | Tests passed / failed / ignored |
|---|---|---|---|---|---|---|
| EN 1996 test-large, `20261223T023847650Z-97795-jz2h1h`, 03:38-04:26 | new, empty | 47.9 min | 38.4 min | 96 (57, 39) | 765 (499, 266) | 187 / 9 / 1 |
| EN 1996 test-small, `20261223T032702910Z-35574-8u3m2r`, 04:27-04:37 | filled by the run above | 10.2 min | 9.3 min | 12 (12, 0) | 94 (23, 71) | 246 / 1 / 1 |
| EN 1996, filtered to single tests, `20261223T034518725Z-92513-r88ogh`, 04:45-04:49 | filled | 4.2 min | 4.1 min | 0 | 9 (0, 9) | 2 / 0 / 0 (the rest filtered out) |
| DIN V 18599, `20261223T034933664Z-9037-38hr63`, 04:49-04:56 | filled by EN 1996 | 6.9 min | stopped | 0 | 23 (15, 8) | did not compile: `let` chains need Rust 2024, in `semio-s-artifact-norm-din18599-checks` |
| EN 1995 test-small, `20261223T035636191Z-29931-udzpbo`, 04:56-05:11, fleet-first **on** (compare with its next repeat) | filled | 15.0 min | 14.4 min | 8 (8, 0) | 123 (79, 44) | 266 / 7 / 1; offload fallbacks 23 infrastructure, 5 path-dependent |
| DIN V 18599, `20261223T042030671Z-27180-bd0wm5`, 05:20-05:23 | filled | 3.4 min | 3.3 min | 0 | 27 (11, 16) | 105 / 2 / 0 (checks and scene library tests fail); offload fallbacks 5 path-dependent |
| EN 1996 test-large, `20261223T043858301Z-92197-iqoz0s`, 05:39-06:01 | filled | 22.6 min | 13.7 min | 0 | 65 (46, 19) | 197 / 0 / 1; offload fallbacks 11 infrastructure, 3 path-dependent; declined: 4 no idle machine, 1 not portable |
| EN 1995 test-large, `20261223T051519935Z-79184-akei4p`, 06:15-06:57 | filled | 42.0 min | 17.1 min | 8 (8, 0) | 65 (26, 39) | 163 / 3 / 1; offload fallbacks 13 infrastructure, 1 path-dependent |
| EN 1995 test-small, `20261223T060039831Z-18858-3fr6cl`, 07:00-07:12, fleet-first off | filled | 11.8 min | 11.2 min | 9 (9, 0) | 55 (4, 51) | 270 / 2 / 1; offload fallbacks 45 infrastructure |
| EN 1996 test-large with both test patches, `20261223T061833249Z-3527-mjj6qu`, 07:18-07:44 | filled | 25.9 min | 19.4 min | 12 (12, 0) | 80 (29, 51) | 200 / 0 / 1; offload fallbacks 32 infrastructure, 3 path-dependent |

The filtered EN 1996 row and the DIN V 18599 row are no basis for an estimate. Why units fell back after an infrastructure error: `offload-deadline-fallbacks-2026-12-23.md`.

Offload that did not happen: large: no idle machine 167, queue timeout 40, not portable 23, fell back after an infrastructure error 17; small: 24, 1, 2, 43 (deadline, 30 s and more).

`20261223T033735624Z-70564-zh1207` (04:37) was stopped on purpose (wrong feature set) and is not counted. `20261223T042501699Z-39490-dmktcy` (05:25-05:33, 95 compiled, 87 on the fleet, no tests) ended with exit 143, stopped from outside, and is not counted either.

## For an estimate

- A norm on a new lane: about 50 min (compile about 40, tests about 10), one sample. Lost cache entries (proc macro identity) are in this figure.
- The next run of the same norm on the filled lane: about 10 min, one sample.
- Both are one norm on one night with one run at a time; a second norm on the same lane has not been measured.

## Failed tests
- 20261223T043858301Z-92197-iqoz0s (EN 1996 test-large, repeat): none; the 9 failures of the first large run did not recur.
- 20261223T023847650Z-97795-jz2h1h: `checks_compliance::committed_dsl_pack_assets_parse_and_assert_verdicts` `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` `tests_11::regen_dsl_and_pack_assets_match_the_codecs_or_bless` `tests_2::renders_the_computed_checks_without_an_evaluate_command` `unit_tests::handcrafted_workspace_tests::the_elevation_commits_opening_rows_with_insert_and_remove_item` `unit_tests::handcrafted_workspace_tests::the_eccentricity_window_commits_concentrated_loads_with_insert_and_remove_item` `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` `example::compliant_example_dsl_asset_parses_and_passes` 
- 20261223T032702910Z-35574-8u3m2r: `compliance_tests::committed_dsl_pack_assets_parse_and_assert_verdicts` 
