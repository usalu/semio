# Worker close receipt source recovery

The native integration run `20261226T214324107Z-18904-5kzkll` stopped before running tests because the current tool implementation could not be promoted. Its source snapshot lacked the Backbone close receipt module imported by the wire encoder and decoder.

The missing source was restored to its authored location from the workspace-origin snapshot `61236661e64ead5b4b4b8dbbf923b42811c2e15cedf4af83ecb9be359b940916`. Its listed SHA-256 `e368f6e86cf12c1a549825553b7d08ebf2f357400a7b117bb1225e758d7bc5f3` matched the source, the restored file and two additional snapshots. The protocol's focused Ajv and wire round-trip test passed all 18 assertions under `20261226T215633333Z-63961-pfffpu`. The promoted native tests were resubmitted as `20261226T215640697Z-65253-v26p5u`.
