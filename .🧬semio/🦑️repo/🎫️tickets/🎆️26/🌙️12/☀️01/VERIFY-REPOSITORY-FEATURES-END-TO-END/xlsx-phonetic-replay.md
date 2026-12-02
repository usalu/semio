# XLSX Phonetic Replay

The optional `--phonetic` replay uses the existing Strict and Transitional rich-phonetic witnesses within each profile's existing host. The browser driver checks A1 `東京`, edits to `Tokyo`, saves, changes to its existing unsaved sentinel, then reopens and checks the saved value. The independent oracle compares base-text cells and Calamine's full grids, requires E1 `長崎`, and checks the untouched shared-string annotation's raw text `ながさき` and its range attributes. Existing escaped-text and marketplace selections remain optional.

Python syntax and combined dry-run preflight passed. Synthetic saved packages passed the oracle for both profiles; packages with the E1 phonetic annotation changed failed for both. The temporary packages were removed. No browser, host, or stale Office core was launched, and the synthetic checks are not a product round trip.
