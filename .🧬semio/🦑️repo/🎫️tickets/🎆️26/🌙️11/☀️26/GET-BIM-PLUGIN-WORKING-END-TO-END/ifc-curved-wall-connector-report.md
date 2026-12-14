# Curved Wall Straight Connector

Private stage `ifc-curved-wall-connector-draft`, updates SHA-256 `1048344082dd33a78c4802a19e6bdb8bfa8c1251ba4a6757041c5e97c9726211`, adds typed open-polyline and continuous-segment receivers for the first straight connector after the Basement Bay outer arc. The exact predecessor is `zzo-house-bcf-basement-bay-first-arc`; the child additionally requires the separately staged `zzp-curved-connector-point` verifier and `zzq-curved-outer-end-receipt` getter.

The producer checks the prior typed arc, the same writer's actual point rows, and the original arc endpoint ID before preserving the ordered point references. It retains both new IDs and provides verified replay and frontier checks. The upper owner must revalidate the original curved-wall source and typed point owners on every turn, including that the connector is straight. No top-level mount was changed.

The staged one-item line-donor regression has not been compiled or run. Tree-sitter parsed both final Rust files in run `20261212T164957679Z-18632-itf8wz`. This proves syntax only; it does not check the separately staged dependencies, controlled retirement, source-backed fixture, or external IFC parity.
