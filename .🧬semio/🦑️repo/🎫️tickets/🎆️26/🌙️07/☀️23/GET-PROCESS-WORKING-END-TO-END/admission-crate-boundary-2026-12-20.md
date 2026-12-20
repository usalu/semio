# Admission crate boundary

The descriptor dry-plan rejected the recovered admission package because its crate root imported `super::version`. The live source was an older nested-module generation while the recovered manifest made that same source a standalone crate root. Peer m02 supplies the matching source: it imports the existing launcher-context crate and exposes the items needed by the CLI nested module. The restored source matches m02 SHA-256 `0b2b1be50ed635bf2db7154be093e496c82d156c608220336817152d111a695a`.

The focused production crate-root gate failed before the repair (run `20261220T160838740Z-62826-aymmy5`) and passed after it (run `20261220T161004092Z-65032-p3xxnw`). No Cargo build was started; the descriptor plan must verify the complete graph. The broader pre-existing gate suite cannot currently load its unrelated scoped fixture because it is an object instead of an iterable.
