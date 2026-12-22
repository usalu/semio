# Validated snapshot checkpoint

The managed descriptor failed E0061 because `ValidatedSnapshotRecordReceiving::admit_box` accepted the typed checkpoint but omitted it when calling its six-argument `admit`. The call now passes the exact provided callback; `admit` stores it and the existing step invokes it for each bounded validation frontier. The paid box grant and original source control are unchanged.

The existing boxed admission test now verifies callback identity alongside its backing allocation checks; an existing separate test exercises checkpoint ordering using the neutral Pack fixture. A focused source contract check passed (`20261220T172855026Z-58033-0uwyms`). Codec manifest `repo limits` passed with a near limit warning (3348/4000 test active lines; fleet memory readings unavailable). No Rust build was started; managed compilation and the Rust test remain necessary.
