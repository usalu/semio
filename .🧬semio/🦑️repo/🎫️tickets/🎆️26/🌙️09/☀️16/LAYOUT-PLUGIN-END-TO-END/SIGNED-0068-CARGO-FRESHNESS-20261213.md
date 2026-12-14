# Signed React 0068 reused a kernel compiled from a different source cut

At 08:16 CET, Signed React 0068 failed with the same missing-variant diagnostic as 0067. Run `20261213T071718942Z-43563-ztyehx` inspected all three source facts independently. The 0067 cut had zero original-media effect variants and SHA-256 `088ec56e08c3c2af16564c9fd33200bf8392036211d28a21002008fa0cfde3a6`. The current checkout and the 0068 cut `d612a12d1680e926b832160a6e7754cbdc2395a238857405ce305cc06e2c9d88` both had all nine variants and the identical SHA-256 `d532217df7f13e8beb55fc30b9f02603bd0553fa8a3c7669ae455943d40f6d2a`.

Despite the changed cut, Cargo reported `fresh:true` for `semio-framework-kernel` and selected `libsemio_framework_kernel-db8181a7cd407bfe.rlib` in pooled lane `q380849`. Read-only inspection in run `20261213T071811389Z-44103-dry7ov` showed that the actual dep-info fingerprint still pointed to the absolute 0067 source path, which remained on disk as an immutable snapshot. The reused object was produced at 07:04 UTC during 0067. The newer target view did not isolate the build directory containing that fingerprint.

A source-aware build lane or equivalent pre-spawn admission must keep Cargo’s mutable freshness state scoped to the physical source origin. The content-addressed unit store can continue to reuse unchanged compiler outputs through checked source and dependency keys. A regression should keep two immutable source cuts alive, vary a library API, and assert that the ordinary downstream consumer rebuild sees the second cut. The old caches and both cut directories were preserved for diagnosis.

## Actual retry on the same source

Attempt 0069 reused the exact repaired `d612a12d1680` source. Run `20261213T073124510Z-54827-4aokud` observed the actual changed target lane `q825131`. By 08:32 CET Cargo had reported 380 artifact records in that build. This confirms the live ownership change. The repaired kernel and descriptor still require their own successful compiler records.
