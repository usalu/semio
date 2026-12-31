# Draw WebAssembly startup size breakdown

The release verifier now reports total uncompressed bytes and code, data, and custom-section payload bytes for the exact issued Draw core paired with the packaged browser module. The scanner reads section headers and seeks across bodies, so it does not allocate or copy the 191 MB core. The published inventory already reports compressed and startup totals.

The cached prior core measures 191,019,048 bytes. Its executable code section accounts for 175,265,946 bytes (91.8%), data for 14,268,515 bytes and custom sections for 92 bytes. The cached artifact cannot prove production freshness, but this measurement rules out debug/custom stripping as a material optimization for that artifact. No shipping optimization flag was changed.

Two verifier tests passed in `20261230T153520795Z-57621-mqjn19`. Node independently validated the shared fixture and read its custom section in `20261230T153520794Z-57622-h7xhm5`; the two release source-policy checks also passed. The managed producers are still running and waiting for host capacity. This is diagnostic evidence, not a fresh browser startup measurement.
