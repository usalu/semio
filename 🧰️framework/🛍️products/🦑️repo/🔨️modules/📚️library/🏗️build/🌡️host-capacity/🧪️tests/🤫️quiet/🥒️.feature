@capability-host-capacity-quiet-forecast
@oracle-host-capacity-numpy-quiet-forecast
@comparison-ordered-json-v1
Feature: The door keeps a quiet forecast until work really runs
  A run whose class executed nothing last time holds only a small quiet grant. The door that re-enters under the
  grant it holds starts at once beside a full machine, tells the tool all its jobs and never grows the grant. A run
  whose process tree outgrows the quiet reservation grows although no executor asked, says so in the language of the
  run, and is learned as work. Every learned outcome and the forecast that follows it are judged by a numpy model of
  the decayed quiet and busy weights, the follow-up window and the weighted quantile of the quiet peaks, from an
  empty store, random stores and the live store of 14:50 in which every run had been learned busy.

  @id-reentered-door-keeps-the-quiet-grant
  @level-quick
  @mode-conformance
  Scenario: The door re-enters under the quiet grant it holds
    Given the stored runs and replays shared://🤫️quiet/🔣️.json
    When a run of a class whose earlier runs executed nothing is admitted beside a full machine and re-enters under that grant to start the tool
    Then the re-entered door starts at once, tells the tool all its jobs, never grows the grant and the run is learned as quiet

  @id-outgrown-quiet-reservation-learns-work
  @level-quick
  @mode-conformance
  Scenario: Work no executor announced is learned as work
    Given the stored runs and replays shared://🤫️quiet/🔣️.json
    When a quiet run comes to hold more than its quiet reservation although no executor asked for capacity
    Then the reservation grows anyway, in German for a German run, and the run is learned as one that executed work

  @id-learned-outcomes-equal-the-numpy-model
  @level-quick
  @mode-differential
  Scenario: The learned outcomes equal an independent model
    Given the stored runs and replays shared://🤫️quiet/🔣️.json
    When each run of every replay is learned by the real door
    Then whether it executed work and the forecast before every run equal the numpy model
