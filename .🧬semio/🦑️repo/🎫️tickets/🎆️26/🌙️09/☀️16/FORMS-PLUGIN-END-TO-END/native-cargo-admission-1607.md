# Native Cargo admission at 16:07 UTC

g1-m11 came out of setup and registered with fleet admission (20261228T155820893Z-51138-8suiqf). The declared Hub library check request 20261228T155859195Z-52697-jtlg19 received a local 2,048 MiB startup grant after 202 seconds. It then waited for the local replica to publish a position until the 300-second caller timeout. The cancelled run exited 130 and the remote running registry had no g1-m11 claim (20261228T160414246Z-63939-rw77rs, 20261228T160440386Z-64921-r1jj0b). No remote compile result was produced.

A read-only outer-capacity probe requesting 2,048 MiB entered the normal queue and was cancelled before admission (20261228T160606230Z-67704-ukbc8t). Direct native Cargo metadata with --offline, --locked and --no-deps succeeded on the exact Forms composition (20261228T160639302Z-68885-8l58k9). The same native entry point queued even update --help for a 512 MiB tool-query grant. That probe was cancelled before execution (20261228T160646276Z-69138-yj90uf). The metadata command reads manifests and does not resolve or refresh the lock.

The original exact workspace lock refresh remains the only writer. The full Forms build and packaged browser smoke continue waiting for its receipt.

The later unlocked metadata probe used a synthetic two-package workspace under this ticket’s generated directory. It entered the managed 512 MiB tool-query queue and was cancelled before launch or a write (20261228T164412684Z-78130-36wca4). The repository’s automatic reinstall also deferred to an earlier capacity request (20261228T164458516Z-80025-ijnlpg).

At 17:50 UTC the signed process dry run dec1a6f96d36 was created for the local worker g1-m22 (20261228T175009717Z-55877-q9jvv2). It expires at 18:05:11 UTC. Its first status was requested with no pickup owner (20261228T175016745Z-56076-rbnnh0). No process was selected or terminated.

The dry run expired without a pickup owner or result (20261228T180544747Z-90860-l6ebmx). The Forms build and its packaged smoke runner remained attached to the original Cargo refresh.

The local signed stale-process preview 961a3e408139 was never claimed and ultimately expired, yielding no cleanup candidates (20261228T161226187Z-81166-zcp1bk, 20261228T165817240Z-11505-qxqptc). No process was reaped. The original workspace lock writer was still waiting at 16:58 UTC (20261228T165817240Z-11507-ur8hhq).
