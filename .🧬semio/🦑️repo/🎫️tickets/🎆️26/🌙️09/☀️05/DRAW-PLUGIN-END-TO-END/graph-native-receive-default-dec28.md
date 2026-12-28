# Graph port native receiving

The live IoPortSpec already carries a peer's NativeReceive derivation with cardinality declared as default_text="!" and visible's default function made const. The native receiver expansion explicitly accepts literal defaults on named String fields and path defaults on bounded primitive fields. The controlled DslValue decoder does not trigger the separate deserialize_with restriction.

The existing neutral value-derive fixture native-path-default.json explicitly covers the exact cardinality String literal and rejects a String path default. No source was changed in this audit and no Rust compile was run; the current live build must confirm the complete expansion.
