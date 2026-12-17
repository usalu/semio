# Native Archive Export

## Kernel-Owned Archive Pair

`native-kernel-archive-pair.DRAFT.patch` adds the exact archive/roster pair decoder and its public type to KernelPool. `native-archive-export.DRAFT.patch` retains the ProgramBridge command and observer, calling the KernelPool decoder and publicly reexporting its type. Both patches are generated from live source by their matching stage scripts. They require composition with the separately staged KernelPool portable archive and import changes.

The exact native pair fixture passed against the real protocol types, including mismatched sequence, order, duplicate, error and size rejection. The source closure scan over the export patch reports ProgramBridge 259,482 bytes and the separate pair patch reports KernelPool 160,223 bytes; these are independent overlays, not a combined-build measurement. A production graph compile and combined overlay census remain necessary. The shared KernelPool I/O helper is a possible further consolidation but presently takes `io::Result` whereas the export closure has `Result<_, String>`; this stage retains its tested existing worker ownership.

## Native Frame Fault Extraction

`native-frame-fault-extraction.DRAFT.patch` moves the native AppFrame fault and dispatch-report formatter and ProgramFault constructor unchanged into KernelPool and reexports the functions to the original ProgramBridge caller. It relies on the `semio-framework-value` dependency in the independently staged native snapshot KernelPool patch. The isolated source census measures ProgramBridge 258,019 → 255,447 bytes and KernelPool 158,641 → 161,422 bytes, with 53 added KernelPool active lines. Combined composition must be scanned because it shares source roots with the native import and pair patches.

`test-native-frame-fault.py` compiled the live and staged functions against retained real native framework, value, and protocol libraries; equality passed for empty, plain, invalid UTF-8, and malformed report inputs. The fixture supplies a structural ProgramFault stand-in because the contracts crate artifact is unavailable; an exact full graph compile and encoded valid fault/report coverage remain outstanding.
