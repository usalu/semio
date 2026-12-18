# Background refresh claim repair

The inactive refresh test imported a removed claim helper. The production trampoline also dynamically imported a removed idle-claim helper, which made a real detached refresh fail before it started. The trampoline now uses the existing per-entry promotion claim before launching its separately capacity-admitted refresh worker. The test exercises that same claim and join behavior rather than a removed global-lock API.

Synthetic retained pointers now include canonical source headers, and their foreground promotion capacity is injected so the test cannot enter the real admission queue. The first test run encountered the stale synthetic pointers and briefly queued its own reservation; that owned test was cancelled before this correction. The requested `check-native-priority-lock.ts storage` then passed 7 tests and 100 assertions, including the snapshot lock and independent pressure oracle, refresh coalescing, and stored-only light behavior.
