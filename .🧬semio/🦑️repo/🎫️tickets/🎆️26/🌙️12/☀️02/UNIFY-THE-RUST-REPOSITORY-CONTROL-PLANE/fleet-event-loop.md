# Fleet Status Event Loop

## Cause

A 20 ms timer alongside all 17 production readers arrived up to 7,377 ms late. The fleet deadline callbacks themselves were up to 2,401 ms late. The native children worked independently, while shared synchronous reads delayed Bun’s pipe callbacks and timers.

A five-second Bun CPU profile attributed about 1,467 ms of synchronous shared-store work to the memory mirrors, 1,019 ms to worker enrichment, 716 ms to compile health and 641 ms to broken boards. The worker enrichment opened addresses, partitions, collection receipts and mapping reports serially. The important costs were the synchronous filesystem calls, not aggregation.

## Changes

- The status readers now use bounded asynchronous file observation. Requests check cancellation before and between descriptor operations. Broken boards retain physical-file admission, freshness checks remain in force for mapping records, and missing, oversized or malformed observations keep their original meaning. Valid memory, broken and health observations publish progressively, and cancellation retains the last published values. Worker readiness publishes before enrichment.
- The Rust metric reader now inventories ring tiers once per origin before opening canonical tier names. Live publishing origins expose five rings and one live origin exposed none, while the old reader always tried 16 names per origin. Directory enumeration is bounded and retains direct access to known names if listing is denied or polluted. Format validation, per-tier precedence, torn-row handling, merged counter values and the five-second fleet deadline are unchanged.
- The remote fleet load request now receives the same cancellation signal as its owning source.

## Live macOS measurements

The collector ran against the real checkout and store. All values in the table are median source callback elapsed milliseconds, with successful responses in parentheses. Each column has three rounds, before the changes, after asynchronous filesystem reads, and after the native ring inventory. These sequential runs shared a changing host and store.

| Source | Before | Async reads | Async and ring inventory |
| --- | ---: | ---: | ---: |
| backlog | 5694 (0/3) | 2731 (3/3) | 1496 (3/3) |
| broken | 4042 (3/3) | 1721 (3/3) | 786 (3/3) |
| health | 4042 (3/3) | 1981 (3/3) | 778 (3/3) |
| leases | 3537 (3/3) | 665 (3/3) | 468 (3/3) |
| capacity | 3539 (3/3) | 689 (3/3) | 472 (3/3) |
| bazel | 3537 (3/3) | 689 (3/3) | 468 (3/3) |
| storage | 5694 (0/3) | 1992 (3/3) | 1120 (3/3) |
| sealed | 651 (3/3) | 610 (3/3) | 439 (3/3) |
| generation | 662 (3/3) | 621 (3/3) | 439 (3/3) |
| scheduler | 678 (3/3) | 639 (3/3) | 439 (3/3) |
| fleet | 5694 (0/3) | 948 (3/3) | 566 (3/3) |
| workers | 5694 (0/3) | 5001 (1/3) | 2021 (3/3) |
| memory | 4042 (3/3) | 2106 (3/3) | 956 (3/3) |
| cas | 4106 (3/3) | 726 (3/3) | 473 (3/3) |
| offload | 3501 (3/3) | 665 (3/3) | 442 (3/3) |
| rates | 5694 (1/3) | 5001 (0/3) | 1762 (3/3) |

The longest shared loop gaps were 4,927–7,377 ms before, 311–848 ms after asynchronous reads, and 367–768 ms in the final series. Before the changes, some timeout callbacks ran 159–2,401 ms past their deadlines. With async reads those callbacks ran within 1 ms. The final collector rounds completed all 17 sources in 4,198, 2,022 and 1,827 ms. The same trace timestamps first and last partial publications and actual source settlement for each reader. A final profile attributed about 569 ms of the remaining startup stall to synchronous sealed tree drift, with around 34 ms in sidecar closure verification. [Collector and Bun profile probe](trace-fleet-loop.mjs)

Public `repo fleet status` returned its first JSON bytes in a 3,202 ms summary median and a 2,198 ms detail median, from 5,101 and 5,087 ms in the intermediate series. One summary still took 5,181 ms. A separate three-round detail and origin series gave 4,216 ms and 1,477 ms medians, respectively. All full-detail sources succeeded in that series. The number of comparable worker trees varied with the live observations. [Public command probe](trace-fleet-human.mjs)

## Verification

The shared JSON fixture covers the byte limit, freshness, cancellation, missing and non-file cases, and permitted or refused symlinks. Ajv validated the accepted records. The asynchronous batch contract also verified that cancellation after a publication retains exactly the completed record. The TypeScript suites passed 130 tests and 8,575 assertions, including independent Ajv, Python and Cargo checks. All five Rust metric tests passed against the checked-in Python and TypeScript ring corpus, including the anomalous directory listing. The complete native CLI built against the pinned Rust toolchain. The subsequent disconnected Linux ARM64 check passed native workers, rates and backlog and the Bun bounded-record fixture. Native Windows execution remains unverified. [Linux verification](native-sealed-drift.md)
