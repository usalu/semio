# Partial daily report samples

The results report now weights a daily series sample by the actual filled hours in that day. A 25-hour run yields sample widths 24 and 1, so its duration curve has 25 hours rather than 48. A complete day remains 24 hours; zero filled hours produce no samples.

The adjacent report table had the same duration error in its means: it averaged daily samples equally even when their covered hours differed. Its mean now weights each sample by its intersection with the requested bucket; minimum and maximum retain the same participating samples. For values 10 for 24 hours and 30 for one hour, the whole-run mean is 10.80; a clipped [12,25) span is 11.54. The chart span and complete-day semantics are unchanged.

Audit: hourly traces read exactly `hours_filled` hourly values; the month series uses `months()`, which clips its last count to filled hours; the run series uses `hours_filled`. No additional sample-count correction was found. Trace selector identity and CSV cadence headers are a distinct issue, handed to the root owner after releasing report claims.

`✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs` contains a real-ledger public report law for 0, 1, 24, 25, 48 and 49 filled hours, day/hour/month/run counts, duration length, clipping and means. It is written but not compiled or run. The schema-backed `partial-day.json` fixture and `partial-day.test.ts` provide independent AJV, explicit hourly expansion and SQLite weighted-mean evidence. Predecessor failed the source regression in 20270101T110035290Z-40769-ugb8vn; corrected source passed 3 tests and 23 assertions, including Rust syntax parsing, in 20270101T110237821Z-42997-4uotz3.

Results package source admission passed in 20270101T110208589Z-42444-q4tawd: production 115482 bytes / 2060 active lines / 12 files, test-inclusive 189654 bytes / 3283 lines / 24 files. No native compiler was queued.
