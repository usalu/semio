@capability-staffage-transport
@oracle-mathjs-staffage-transport
@comparison-ordered-json-v1
Feature: Transport on catalog assets
  The real assets drive the transport solver through the real evaluator.

  THE REFERENCE is mathjs: the oracle solves the same fields and measures every distance, extreme and equality with `math.distance`, `math.max`, `math.min` and `math.deepEqual` instead of the comparisons of the subject; the subject states the measured figures and the contract bounds.

  @id-play-equals-scrub
  @level-quick
  @mode-differential
  Scenario: Playing equals scrubbing across clip loops
    Given the walking commuter in cold air
    When the field is solved in time order and then in reverse order with a cold cache
    Then the fields are bit-identical

  @id-loop-continuity
  @level-quick
  @mode-differential
  Scenario: Parcels stay continuous at the loop boundary
    When fields just before and after each walk-cycle loop boundary are compared
    Then no parcel moves farther than its speed allows
    And more than sixty parcels were compared

  @id-breath-origin
  @level-quick
  @mode-differential
  Scenario: Breath leaves the nostrils or the mouth and never the plume anchor
    Given the walking commuter at 6 s
    When the emitters and parcels of the field are read
    Then breath parcels exist, the plume parcels carry airflow and the nose emitter sits at the nostril anchor

  @id-excavator-states
  @level-quick
  @mode-differential
  Scenario: Excavator operating states
    Given an excavator that ignites at 0.8 s, idles at level 0.2 and runs at rated level 1
    Then no exhaust exists before ignition and the rated flow is five times the idle flow

  @id-vegetation
  @level-quick
  @mode-differential
  Scenario: Vegetation
    Then the oak releases only vapour parcels from distributed anchors and has no respiration

  @id-evaporating-vent
  @level-quick
  @mode-differential
  Scenario: An evaporating vent is solved in the environment of each instant
    Given a kettle boiling in a timeline from cold to warm air
    When the field is solved with the shared session and with its own thermal solve
    Then the parcels are equal

  @id-representation
  @level-quick
  @mode-differential
  Scenario: Representation
    Then the field is identical whatever representation the state is evaluated with
