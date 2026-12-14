# IFC4 SQLite Argument Publication

Private publisher delta 2d2c89259ba95cf2da1b028cbbf326703c6396e691b1b9a6e56f000ff2cba94e and reborrow successor 86555ead6876b35bd2594c2acf8e9f8868b35ad4d1a2b4b455588d41c3a8f5c1 depend on argument-position receipt 5463d3c1f89618e97536e083bcf01688d7db627dc08db4efc218b4de8f966195, class receipt 13360d9901bc99aa10defe9539d8315534f808ba96782d4c3a27224af53f575a and string receipt bd062b42720ee3f144f8867607480cb3a8bb95bd303d1d10b4015255212ab971.

The owner binds the original row, header and argument proofs and a stable output slot. It publishes one scalar, string or reference without a bulk argument vector, waits for the caller to consume it, retires the child, then acknowledges the original argument. The position receipt makes the final acknowledgement retryable if the following phase update is denied. A caller must use ready_step before consuming the slot.

The IfcOpenShell and SQLite oracle verify-ifc4-sqlite-argument-publication.py passed for a simulated unset handoff. A Rust fixture covers one unset argument and denied turns but was syntax-checked only. String/reference publisher fixtures, compiler verification, full row assembly, catalog construction and registration remain outstanding.
