# Actor And Fleet Export Audit

The actor codec names reported absent by static AST audit are both live destructured exports of `createActorCodecBoundaryV1`; shard-client imports them successfully. The auditor did not recognize the exported binding pattern.

The built-artifacts owner really lacked the published artifact publication feature. Live source hash `30358d7896c11942b1d9ba8d4426df10b88d349bcc32a04543c36548652d0774` exactly matched the base of m03 published revisions. Restored published `c6a96393bdceb722c89271d788a3804e77d5b2d1b274f1f949bde81ff8f9fc65`, including the verified owner publication and build/restore integration.

Managed Bun run `20261213T000455963Z-73086-gvcv0h` linked shard-client, both codec functions and the fleet publisher. Existing built-artifacts suite passed in `20261213T000503876Z-73179-8pio23` (5 tests, 31 assertions, including independent Python digest and two-store restoration).
