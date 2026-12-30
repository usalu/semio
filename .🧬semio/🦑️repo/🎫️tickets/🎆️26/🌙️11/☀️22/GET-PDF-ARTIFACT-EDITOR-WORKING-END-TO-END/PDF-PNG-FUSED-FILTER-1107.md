# Adaptive PNG filtering in the mounted codec

The batch encoder now scores the five predictors in one pass and writes only the selected filter into the packed scanlines. The previous row remains a borrowed slice. Lower filter numbers retain priority when scores tie.

- The new allocation assertion failed against the previous encoder in run `110638885Z-85515-wpkyd8`, with two allocations on each nonempty fixture. The mounted encoder used one in run `110713755Z-92276-khuj6o` and matched all five independent scanline and zlib fixtures.
- Complete PNGs remained byte-identical across three existing golden files and passed independent PNG checksum and zlib decoding in `110713742Z-92277-36sg3f`. Total allocations dropped from 15/9/4 to 14/8/3 on those fixtures.
- Nine neutral cases including forced allocation denial matched SQLite in `110713701Z-92275-ehhkxw`. Denying the old scratch allocation size no longer prevents a valid encode. Required allocation failures still return errors.
- The mounted filter matched the detached prototype and its 113-byte scoring slices across all rows in five workloads in `110713800Z-92274-16fyco`. The historical pre-change timing comparison is in [the detached prototype note](PDF-PNG-FUSED-FILTER-PROTOTYPE-1059.md).

This change applies to the synchronous batch PNG encoder. A sealed PDF browser acceptance run is pending.
