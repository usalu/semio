# Artifact and payload source recovery

Restored exact source bytes agreed by authorized peers g1-m01, g1-m07 and g1-server: input-store `dcc5ba4ec2749c86b1f35d8b02444a2cf5144e689f26ac83edad5f9ca5292a72`, wasm reuse `a605b54d01329eabb6e95606a2962fec4d3ce8b38d4f7379aaa7183fd9d5b8dc`, and distribution payload `84188efd4f1bff609427dee8201f2b79ebe27b47c5f874a61247fd02762b2da1`. Their directly required input-store schema was recovered from g1-m01 with SHA-256 `5993178a84054976ac10ccdf5af6446d43fb7f8ef5192194fa7c319d82343e93`.

Focused isolated verification imported all three modules, checked shaping arguments, and compiled raw and gzip WebAssembly delivered with split magic bytes, comparing gzip with Node zlib. Five assertions passed, receipt `20261227T055228002Z-59685-amtqkx`. No build, tool state or real CAS was changed.
