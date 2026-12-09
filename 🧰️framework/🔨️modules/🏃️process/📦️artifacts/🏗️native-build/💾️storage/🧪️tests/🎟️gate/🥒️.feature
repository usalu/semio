@capability-native-storage-reservation-lineage
@oracle-python-sqlite3-native-storage
@comparison-ordered-json-v1
Feature: A native storage reservation serves only the control that issued it and the live controls beneath it
  A reservation issued under one resource control of an Original is presented only by that control and by live
  controls derived beneath it. SQLite, through Python's sqlite3, restates the control derivation as edge and liveness
  tables and decides every presentation with one recursive lineage query.

  @id-issuer-and-live-descendants-present-the-reservation
  @level-quick
  @mode-differential
  Scenario: The issuing control or a live control derived beneath it presents the reservation
    Given the committed relations shared://🎟️gate/🔣️.json and a reservation issued under one resource control of an Original
    When that control, a narrowed child, a renewable child or a grandchild presents it
    Then the reservation is accepted

  @id-every-other-control-is-refused
  @level-quick
  @mode-differential
  Scenario: Any other control cannot present the reservation
    Given the committed relations shared://🎟️gate/🔣️.json and a reservation issued under one resource control of an Original
    When a retired child, a sibling, the issuer's parent, an unrelated control or a fabricated control presents it
    Then the reservation is refused with the original issued reservation requirement
