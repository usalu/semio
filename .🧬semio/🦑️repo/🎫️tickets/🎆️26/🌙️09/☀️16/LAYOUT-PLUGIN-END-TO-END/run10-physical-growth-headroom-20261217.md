# Run 10 physical growth headroom

The lane reservation reported 90.1 GiB free because measureVolumeV1 reaches nativeFreeSpaceSyncV1 and the nearest directory partition's synthetic statfs describes its declared envelope minus measured usage. The inner Rust partition anchor declares 103079215104 bytes. The real filesystem at that same root reported 2065235968 bytes available out of 17178820608 bytes by direct statfs during inspection. The reservation decision used the synthetic number; it was not just a label.

The production compiler lane now bounds the envelope measurement by the actual physical filesystem's available bytes before the growth decision and reservation. It refuses unavailable or invalid measurements. The original envelope measurement remains the raw peer-ledger reference so physical binding correctly participates in the existing cross-image reservation rule. This changes future admitted lanes; the already running run 10 retains its earlier code.

A neutral JSON corpus and schema cover envelope-limited, host-limited and zero headroom. The isolated Bun test passed eight assertions including a SQLite minimum oracle and unavailable/invalid measurement refusal. Source import targets were checked. No managed build or storage mutation was performed in this audit.
