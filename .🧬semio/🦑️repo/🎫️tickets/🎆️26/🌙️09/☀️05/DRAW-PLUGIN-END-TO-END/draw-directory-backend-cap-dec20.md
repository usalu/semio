# Directory Backend Capacity

The framework shard protocol states that the macOS image cap is specific to mounted images; directory partitions have no image maximum. The fixed-capacity birth calculation incorrectly applied that cap by host platform even when a directory backend was selected. It now applies the cap only when that directory's selected backend declares the mounted-volume capability. Existing receipt pinning, host fit and reservation checks are unchanged.

The neutral fixture and independent SQLite oracle reproduced a Darwin directory result of 7,864 MiB instead of the expected 26,624 MiB before the fix. Both selected backends and a previously pinned receipt pass after the change; the existing receipt-reading suite also passed. Already-born undersized partitions keep their receipts and require supported governed recreation. No mounted store was changed.
