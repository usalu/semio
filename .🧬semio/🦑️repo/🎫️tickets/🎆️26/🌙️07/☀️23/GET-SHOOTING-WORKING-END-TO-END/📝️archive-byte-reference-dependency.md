# Archive byte-reference dependency

Native emitter log `.cache/b/r/m/u/l/q1f60b2/semio-cargo-logs/cargo-artifacts-n683Om.log` reported E0433 for `semio_framework_replication::ByteReference` in the store IO snapshot interface. The interface now names the same type through its existing direct `semio_os_spr` dependency, which explicitly reexports it. This changes neither the referenced type nor behavior.

The current live SpaceMember manifest declares `semio-framework-replication` as an ordinary dependency for its related methods (`20261228T141627632Z-46612-1h72g5`). This is source inspection only; no Cargo build was run.
