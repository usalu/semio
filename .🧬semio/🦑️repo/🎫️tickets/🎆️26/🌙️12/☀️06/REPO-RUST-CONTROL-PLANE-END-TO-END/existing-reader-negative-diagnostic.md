# Existing Reader Negative Diagnostic

The official existing-reader regression now requires exactly one JSON refusal with version, mode and refused status. Its failure diagnostic identifies the mode, exit, signal, stdout presence and only allowlisted refusal text. It never logs arbitrary child stderr. The child uses the issued per-test artifact directory.

Official run `20261217T011339378Z-65874-sj5gl8` ended exit 1 on source snapshot `sha256:4906500a6258`; the 3,776 used files remained unchanged. The positive child completed and parsed. The first negative case, `missing`, returned exit 1 with no signal but no stdout and no recognized expected refusal; the test properly fails instead of treating arbitrary failure as proof. Its underlying cause remains unestablished.

## Bounded Source and Trace Audit

Read-only extraction `20261217T011528367Z-67359-vp8xol` found no retained child stderr: the test captures it and outputs only the allowlisted diagnostic. Occurrences of the expected missing-journal message are in the printed parent source, not child evidence. The `missing` process receives a fresh invocation, enters the captured-runtime provider, creates its own artifact child and lease directory, opens and observes storage, then attempts the missing-journal observation. An exception in any of those steps or an unexpected observation error produces the observed exit without the required JSON. The existing trace cannot distinguish closed scope, bootstrap refusal or runtime failure; no cause is asserted. An exact diagnosis needs a bounded allowlisted child-error classification captured inside that process or its parent before stderr is discarded.

## Closed Stage Marker

The isolated child now reports one allowlisted stage on unexpected failure; the parent prints only that marker and allowlisted diagnostics. The official run `20261217T011638452Z-68596-yz2hjp` reached `missing: stage=cleanup` and exited 1 without refusal stdout. The marker is assigned only when `image.close()` throws, so it localizes an actual cleanup exception; it does not establish whether an earlier primary error also occurred. The run is bound to `sha256:573437860928`, and one of 3,776 used files changed live, so no current-live claim follows.

## Structured Refusal and Confirmed Close Replay

`RepoErrorV1` exposes a machine-form message and qualified catalogue key, not rendered English. The isolated test now checks the exact invalid code and native-build key for each negative mode. The borrower records rejected accepted work and replays the same object on close; missing and partial require that exact replay, foreign requires no cleanup error. Unexpected cleanup errors remain failures. No production borrower code changed.

Official run `20261217T012123753Z-73184-zmpbbm` passed one test and 23 assertions, covering the positive and all three negative modes. Its source snapshot is `sha256:e1519405db7e`; all 3,776 used files remained unchanged on the live tree.
