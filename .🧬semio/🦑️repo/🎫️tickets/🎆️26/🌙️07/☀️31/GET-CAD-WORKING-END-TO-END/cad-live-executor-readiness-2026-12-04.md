# Live Linux executor readiness

The g1-server scheduler first advertised closure `54985197b7c7` on disk while still running `6d0c2419ea0a`. PID 90505 subsequently advertised the exact new closure as both running and on disk. A signed Linux preflight after convergence still returned zero compatible workers. Reconstructing the exact offer through the normal fleet CLI showed linux/amd64, the checkout-test format, test capability, g1-m04 pin, and 3072 MiB. The authenticated scheduler census at that point omitted g1-m04, despite the worker's published readiness file. This explains why a readiness-only retry could fail after the placement fix was live.

The Linux retry now requires a current, compatible, registered executor with a free slot and positive scheduler headroom. It can also require the exact running scheduler closure. Six watcher tests passed, including SQLite-independent convergence and slot rules and compilation of the exact cache and scheduler queries. The guarded retry is live as PID 35400, session 62614. It has already observed the expected running closure and a registered, compatible g1-m04. It is holding because the signed worker report measured load 18.6 on 12 cores against the 1.5-per-core ceiling. Its preflight and browser have not started.

The signed macOS attempt to run the transport and scheduler tests tried g1-m01 and g1-m02. The terminal reported one compatible worker and zero with headroom, with no executed test verdict. The last direct local scheduler test ended due to warden alarm `17833.be4b38a3@1796390876649`. A capacity-managed run of the updated worker test is live in session 10409, with output in `🗑️generated/cad-checkout-verdict-short-log-retry.log`.

## Fleet command diagnostics

The normal fleet CLI now renders the refused-log notice through its diagnostic progress path. Its machine-readable stdout stays a single verified verdict. The command-level test failed red because the client-only callback had no CLI consumer. The actual command and content suites then passed seven tests with 101 assertions, including English and German notices and one JSON verdict per invocation. Targeted whitespace checks passed.

## Local startup

Port 6020 still refuses connections. Dev graph preparation reached 579 completed checks after restoring 393 checkpoints and verifying 1,635,941 memo rows. Native Engagement is still building its authored target and has no test census. End-to-end acceptance remains open.
