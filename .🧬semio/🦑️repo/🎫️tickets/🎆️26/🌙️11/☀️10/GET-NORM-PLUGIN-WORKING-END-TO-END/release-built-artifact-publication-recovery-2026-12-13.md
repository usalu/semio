# Release built artifact publication recovery

The live fleet built-artifact owner was missing `publishBuiltArtifactsV1`, its publication type and the corresponding ownership checks. The exact retained g1-m13 owner `.cache/f/lost/1797048678969-000056-g1-m13` differed only by that publication cohort. A guarded replacement restored SHA-256 `c6a96393bdceb722c89271d788a3804e77d5b2d1b274f1f949bde81ff8f9fc65` over preimage `30358d7896c1`. The owner uses existing verified artifact publication and lease custody; it does not add a remote transport.

A neutral JSON publication fixture tests exact owner and file membership and compares the published bytes with an independent Python SHA-256 digest. The new focused test failed before restoration with the absent export (run `20261213T052436926Z-28992-579ksr`). The entire built-artifacts suite passed after restoration with the fixture: six tests and 35 assertions (run `20261213T052511684Z-29538-kch8yc`). A separate Play gate import advanced beyond this module and then exposed an independent missing `sceneOverlayLaneWire` export (run `20261213T052509305Z-29490-izwkf7`). No release build or deployment was attempted.

The next import error was the scene lanes facade omitting `sceneOverlayLaneWire`, already implemented in its lane-contract owner and consumed by the existing neutral fixture. The existing test reproduced the missing export in run `20261213T052541063Z-29944-ja87gj`. Adding the one missing re-export preserved all other facade lines and passed the world3d suite: three tests, 34 assertions, run `20261213T052549748Z-30077-9xxjw2`.

The Play end-to-end module subsequently imported successfully (run `20261213T052557027Z-30168-o61bv0`). This is import-closure evidence only, not a signed build or runtime acceptance.
