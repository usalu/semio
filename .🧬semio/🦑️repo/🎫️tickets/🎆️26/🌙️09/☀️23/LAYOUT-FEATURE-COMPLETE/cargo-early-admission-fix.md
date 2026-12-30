# Cargo early admission fix

Early Cargo admission now measures source usage against the effective boundary of each compiler unit even when generated references receive full early measurement. Refusal, warnings and early reports use the most pressured unit on each axis. Unit identity uses manifest, package, target and kind, and package metadata still tightens the matching unit limit. Existing global-limit reporting remains unchanged.

The embedded data ceiling is enforced from measured data, and the localized report receives its required embedded ceiling fields. The scoped boundary tests cover the matched library, unmatched test harness, package tightening, embedded ceiling and report behavior; the separate shared-vector Python oracle suite also passed. Run: 20261226T150638311Z-26836-h0c2w5 (12 tests, 132 assertions).
