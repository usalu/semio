# ❓️ What the sync asks the store, by kind, file and place (1 January 2027, 12:22 to 12:28)

Real programs (fb1d489b and 5dcbf1db) in a scratch store with 22 other Macs and 303 journal files, quick store, 90 s each; `where-asked-trial.py`, `where-asked.py`. Counted between program and system: what the system answers from its own memory counts too, so the hub sees fewer. git never answers here, so the one file waits in both.

## new at rest: 2746 a minute (open 1818, stat 794, change 115, list 19)
| a minute | kind | file | place |
|---|---|---|---|
| 615 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < read::read_event_spans |
| 242 | open | /v1/origins/<Mac>/retired.json | record::read_text < retirement::lift_drained < watch_store::d |
| 240 | open | /v1/origins/<Mac>/attest.json | record::read_text < watch_store::d < core::ops |
| 240 | open | /v1/origins/<Mac>/retired.json | record::read_text < watch_store::d < core::ops |
| 240 | open | /v1/origins/<Mac>/refused.json | canary::read_refusals_of < core::iter < canary::read_refusals |
| 192 | open | /v1/origins/<Mac>/head.json | read::read_head < read::read_event_spans < _5::spans |
| 169 | open | /v1/origins/<Mac>/retired.json | _6::follow_within < daemon::follow_slice < turns::_0 |
| 169 | open | /v1/origins/<Mac>/retired.json | _11F::repair_register_gap < _6::follow_within < daemon::follow_slice |
| 95 | open | /v1/origins/<Mac>/open-set.json | _12Pu::open_set_record < _12Pu::commit_published < _12Pu::publish_pass |
| 93 | open | /v1/origins/<Mac>/retired.json | record::read_text < daemon::turns < daemon::run |
| 77 | open | /v1/origins/<Mac>/wants.json | blobs::read_wants < _1::INtNtNtNtCs < blobs::read_others_wants |
| 49 | stat | /Users/ueli/.local/share/semio/trial-where/asknew/store | reachable::b < function::FnOnce |
| 46 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < compaction::joiner_jump_of |
| 45 | open | /v1/origins/<Mac>/attest.json | _6::follow_within < daemon::follow_slice < turns::_0 |
| 29 | change | /v1/tmp | store::ensure_directory < store::replace_file < store::replace_origin_file |
| 27 | stat | /v1/heads | read::signature < read::read_flat_heads < rounds::read_round |

## old at rest: 6225 a minute (stat 4301, open 1800, change 104, list 21)
| a minute | kind | file | place |
|---|---|---|---|
| 3984 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < read::read_event_spans |
| 512 | open | /v1/origins/<Mac>/retired.json | record::read_text < record::read_retirement < record::read_retirements |
| 256 | open | /v1/origins/<Mac>/refused.json | canary::read_refusals_of < canary::read_refusals < watch_store::d |
| 254 | open | /v1/origins/<Mac>/attest.json | record::read_text < record::read_attestation < record::read_attestations |
| 230 | open | /v1/origins/<Mac>/head.json | read::read_head < read::read_event_spans < read_all::f |
| 167 | open | /v1/origins/<Mac>/retired.json | _6::follow_within < daemon::follow_slice < turns::_ |
| 167 | open | /v1/origins/<Mac>/retired.json | _11F::repair_register_gap < _6::follow_within < daemon::follow_slice |
| 166 | stat | /v1/origins | store::list_origins < rounds::read_all < start::e |
| 90 | open | /v1/origins/<Mac>/retired.json | record::read_text < record::read_retirement < daemon::turns |
| 61 | open | /v1/origins/<Mac>/wants.json | blobs::read_wants < blobs::read_others_wants < _1::tend_blobs |
| 48 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < compaction::joiner_jump_of |
| 47 | stat | /Users/ueli/.local/share/semio/trial-where/askold/store | reachable::b < function::FnOnce |
| 46 | open | /v1/origins/<Mac>/attest.json | _6::follow_within < daemon::follow_slice < turns::_ |
| 26 | change | /v1/tmp | store::ensure_directory < store::replace_file < store::replace_origin_file |
| 15 | open | /v1/origins/<Mac>/head.json | read::read_head < compaction::joiner_jump_of < daemon::follow_slice |
| 13 | change | /v1/origins/<Mac> | store::ensure_directory < store::replace_origin_file < record::write_activity |

## new one waiting file: 3335 a minute (open 2293, stat 884, change 139, list 19)
| a minute | kind | file | place |
|---|---|---|---|
| 691 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < read::read_event_spans |
| 485 | open | /v1/origins/<Mac>/open-set.json | _12Pu::open_set_record < _12Pu::commit_published < _12Pu::publish_pass |
| 256 | open | /v1/origins/<Mac>/attest.json | record::read_text < watch_store::d < core::ops |
| 256 | open | /v1/origins/<Mac>/retired.json | record::read_text < watch_store::d < core::ops |
| 256 | open | /v1/origins/<Mac>/refused.json | canary::read_refusals_of < core::iter < canary::read_refusals |
| 256 | open | /v1/origins/<Mac>/retired.json | record::read_text < retirement::lift_drained < watch_store::d |
| 221 | open | /v1/origins/<Mac>/head.json | read::read_head < read::read_event_spans < _5::spans |
| 169 | open | /v1/origins/<Mac>/retired.json | _6::follow_within < daemon::follow_slice < turns::_0 |
| 169 | open | /v1/origins/<Mac>/retired.json | _11F::repair_register_gap < _6::follow_within < daemon::follow_slice |
| 103 | open | /v1/origins/<Mac>/retired.json | record::read_text < daemon::turns < daemon::run |
| 77 | open | /v1/origins/<Mac>/wants.json | blobs::read_wants < _1::INtNtNtNtCs < blobs::read_others_wants |
| 56 | stat | /Users/ueli/.local/share/semio/trial-where/asknew/store | reachable::b < function::FnOnce |
| 46 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < compaction::joiner_jump_of |
| 45 | open | /v1/origins/<Mac>/attest.json | _6::follow_within < daemon::follow_slice < turns::_0 |
| 35 | change | /v1/tmp | store::ensure_directory < store::replace_file < store::replace_origin_file |
| 30 | stat | /v1/heads | read::signature < read::read_flat_heads < rounds::read_round |

## old one waiting file: 3423 a minute (open 2908, stat 236, list 153, change 125)
| a minute | kind | file | place |
|---|---|---|---|
| 1568 | open | /v1/origins/<Mac>/segments/<n>.jsonl | engine_history::stored_shas < _12P::publish_pass < turns::_ |
| 544 | open | /v1/origins/<Mac>/retired.json | record::read_text < record::read_retirement < record::read_retirements |
| 272 | open | /v1/origins/<Mac>/attest.json | record::read_text < record::read_attestation < record::read_attestations |
| 272 | open | /v1/origins/<Mac>/refused.json | canary::read_refusals_of < canary::read_refusals < watch_store::d |
| 128 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < read::read_event_spans |
| 128 | list | /v1/origins/<Mac>/segments | engine_history::stored_shas < _12P::publish_pass < turns::_ |
| 92 | open | /v1/origins/<Mac>/head.json | read::read_head < read::read_event_spans < read_all::f |
| 61 | open | /v1/origins/<Mac>/wants.json | blobs::read_wants < blobs::read_others_wants < _1::tend_blobs |
| 46 | open | /v1/origins/<Mac>/attest.json | _6::follow_within < daemon::follow_slice < turns::_ |
| 32 | stat | /v1/origins/<Mac>/head.json | read::signature < read::read_head < compaction::joiner_jump_of |
| 31 | open | /v1/origins/<Mac>/head.json | read::read_head < compaction::joiner_jump_of < daemon::follow_slice |
| 29 | change | /v1/tmp | store::ensure_directory < store::replace_file < store::replace_origin_file |
| 16 | change | /v1/origins/<Mac> | store::ensure_directory < store::replace_origin_file < record::write_activity |
| 16 | change | /v1/tmp/<Mac> | store::replace_file < store::replace_origin_file < record::write_activity |
| 16 | change | /v1/origins/<Mac>/activity.json | store::rename_with_retry < store::replace_file < store::replace_origin_file |
| 11 | stat | /v1/heads | read::signature < read::read_flat_heads < watch_store::d |
