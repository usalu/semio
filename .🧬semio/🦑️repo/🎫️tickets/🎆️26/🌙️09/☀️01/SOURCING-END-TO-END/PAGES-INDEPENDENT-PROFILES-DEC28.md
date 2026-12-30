# Pages verification across independent browser profiles

The candidate verifier now completes each independent browser profile after a preceding profile fails, while preserving the original profile-specific error. It runs the desktop, phone, tablet and graphics fallback checks sequentially to bound browser memory. A failure in any listed profile still prevents creation of a staging receipt. Cancellation stops the next profile and preserves the exact cancellation reason.

The neutral fixture covers ordered success, failures in two independent profiles and cancellation during collection. A Lodash comparison verifies the returned successful profile roster independently. The six-test Node run also covers inventory cancellation within a large file and the existing staging/recovery transaction. These are harness and fixture verdicts. The current native artifact still needs the actual browser profiles.

The local Pages checkout inventory was verified again at 11:45 UTC. Site `8c25976c3179ded0` contains 274 manifest-listed files and 92,500,233 payload bytes. All 275 physical captures including the manifest matched, and CNAME is `sourcing.semio-tech.com`.

The artifact reader now also rejects directory spellings that collide after case folding or Unicode normalization, and file/directory conflicts in either roster order. Release and previous-install inventories use the same path prefix admission. A neutral six-case corpus and independent SQLite oracle reproduced a mixed-case directory that the old reader accepted. All eight combined verifier, catalogue, cancellation and staging cases passed. The earlier real Pages inventory also passed the stricter reader.

The full targeted Pages and staging Node rerun at 12:34 UTC passed all 26 tests. The managed component build then progressed through the extension package-preparation phase. Production browser probes require the new immutable site candidate.
