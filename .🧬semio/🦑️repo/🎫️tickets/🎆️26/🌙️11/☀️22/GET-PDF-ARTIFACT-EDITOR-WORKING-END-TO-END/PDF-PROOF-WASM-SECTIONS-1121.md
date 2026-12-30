# Installed proof core size

A streamed inspection of the exact Rel5 Pages checkout completed in `112055192Z-2067-r35pgy`. The primary compressed core is 30,395,259 bytes, digest `cc009fe1519dc5bb3761895b4c592c920617d7ac18a1a9baa6799019aa9a6e13`. The decoded core is 218,474,095 bytes. Its code section accounts for 199,648,468 bytes and its data section for 17,437,777 bytes. The only custom section is the 92-byte producers record. Its two sibling cores total 1,161 compressed bytes.

The inspection never held the whole decoded core. A synthetic split-chunk fixture and truncated-input control also passed. The published PDF boot historically fetched the primary core by readiness. The current loader already streams gzip into WebAssembly compilation. The measurement supports reducing linked code and dependency reach for a future build, while the independent renderer import path accounts for another 11.8 MB on disk. No files in the installed projection changed.

See [startup payload trace](PDF-STARTUP-PAYLOAD-TRACE.md) and [core loader critical path](CORE-LOADER-CRITICAL-PATH.md).

The streamed body census in 115647339Z-76703-ok97w5 measured 511,513 bodies. The 277,407 bodies from 128 through 8,191 bytes account for 178,826,768 bytes. Only 13 bodies exceed or equal 65,536 bytes and together account for 1,189,489 bytes. This favors investigating broad linked code reach, generated specializations and package codegen policy over targeting a handful of unusually large functions. Function names and package attribution are absent from this stripped build.
