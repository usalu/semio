# Windows x64 release build recovery

The sealed b9 source produced a 47,914,496-byte optimized PE executable in 17m23s after admission. Its SHA-256 is `03e13c350d76ca7c48e3ff9c1cff46afd29b38d586c74dcf7cbf8b9187d89509`. The two independent PE parsers agreed on the entry point, runtime imports and binary identity. Cargo reported 376 first-party artifact events recompiled and 41 external registry events, with zero reused first-party artifacts and zero outside-source first-party paths.

The next optimization build targets sealed 95842 and uses the same source-aware cross-target cache. The signed fleet endpoint advertised execution but returned zero Windows workers. The replicated readiness record for g1-m05 was silent at dependencies with 201 attempts. Native Windows behavior remains unverified.

[Build receipt](🗑️generated/routes/b9a28b33e741-windows-subject.json) · [Artifact provenance](🗑️generated/routes/b9a28b33e741-windows-rebuild-verified.json) · [LLVM and PE inspection](🗑️generated/routes/b9a28b33e741-windows-optimized-pe.json) · [Worker availability](🗑️generated/routes/95842-windows-eligibility.json)

The later capability matrix proved a second MCP entrypoint defect after 95842 was already sealed. I stopped its intermediate Windows compilation during its first registry crate so the corrected global-option candidate can use that reservation. The Windows build for the corrected candidate still has to run. The old b9 compiler cache had a superseded registry key. With its custody lock held, no open files, both source ledgers checked and its independently frozen binary verified, retiring the obsolete compiled files released 1,187,532,800 physical bytes. [Retirement receipt](🗑️generated/routes/b9-windows-obsolete-target-retired.json)
