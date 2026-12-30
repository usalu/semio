# History size measurement

The Nest native build exposed missing `semio_os_spr::measure_history_sealed` references in store text IO. The SPR history encoder now shares its record-writing path with a counting sink, and the facade exports the measurement function. Measurement does not retain the resulting bytes and reports lengths beyond the document limit so callers can choose a smaller headless encoding. Encoding retains its existing document-size refusal.

The existing history head-record test compares measured and encoded sizes with and without a seal. A focused `repo test-rust` was cancelled when it began fetching 705 missing crates into a new Cargo lane, to avoid duplicating the ongoing native build. Compilation and test results remain to be confirmed by the ongoing build.
