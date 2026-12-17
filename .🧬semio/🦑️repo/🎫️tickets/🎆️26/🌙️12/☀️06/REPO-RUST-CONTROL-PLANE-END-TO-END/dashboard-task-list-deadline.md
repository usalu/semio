# Bounded Dashboard Task Listing

The daemon lists workspace sessions in pages. The headless `control::tasks` reader accepted the final page even when it arrived at or after the caller's deadline. It also offered a full 50 ms receive to the transport whenever any time remained. This could accept a late roster and expose it to task selection or wait longer than the stated read budget.

The reader now offers at most the remaining budget to each transport poll and checks elapsed time again before applying a received batch. It returns an ordered roster after a timely terminal page. An incomplete list returns the existing timeout error without exposing its partial pages. Transport errors and the single List request retain their existing handling.

The ticket's `dashboard-task-list-deadline-probe.py` compiles the live Rust reader and its poll constant with a scripted clock and connection, checking the result, exact page order and supplied poll windows. Its SQLite mode independently evaluates the same closed `task-list-deadline.json` traces in the dashboard launcher fixtures.

- Before the repair nine of ten traces disagreed with the contract. Four expired lists were accepted. Repo run `20261217T070356238Z-84819-lszq6v`.
- After the repair all ten cases passed in a 384 MiB grant with pinned macOS Rust and SDK 26.5. Repo run `20261217T070432036Z-85348-f8f2bq`.
- Independent SQLite and Ajv passed in `20261217T070350494Z-84693-hintm9` and `20261217T070440457Z-85477-o8n9qs`.

The test includes a deliberately late transport wake to verify that an expired page stays expired. It exercises the exact decision loop with scripted receive timing. Actual daemon socket scheduling, the full dashboard and physical Windows/Linux remain unverified. No dashboard or task was launched.
