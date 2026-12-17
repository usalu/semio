# Composed hosted identity review fix

The missing-publisher fallback previously treated any foreign hosted row with the same IO schema as proof that an editor was a composed host. It now also requires the editor to declare the exact hosted kind, an explicit dependency on the hosted owner, and a unique authored alias activation for that owner. An explicit foreign canonical activation still fails closed, including when its publisher descriptor is missing. Ambiguous canonical activations remain conflicts.

The committed demonstrator descriptors strip foreign kinds from composed apps. If both the standalone publisher and canonical activation are absent, shared schema alone cannot establish that the remaining app is hosted; it is therefore selectable. This is an evidence limit, not a proof of standalone provenance.

The neutral fixture covers unrelated same-schema hosting, exact declared hosting, missing alias activation and explicit missing canonical publisher. The Rust regression uses the committed process and demonstrator descriptors. The SQLite oracle passed all four vectors; both edited Rust files passed `rustc -Z unpretty=ast-tree`. No Cargo build or runtime test was run during the concurrent native build.
