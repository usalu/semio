@capability-build-graph-optional-headroom-custody
@oracle-custody-sqlite-headroom
@comparison-ordered-json-v1
Feature: Optional graph inventory requires actual exclusive custody / Optionale Graph-Inventur erfordert tatsächliche exklusive Obhut
  The build graph retires optional leaves only while it holds nonwaiting exclusive maintenance. Deferred custody
  never inventories the optional tree, acquired custody inventories exactly once inside the custody, a healthy or
  boundary state is a no-op, pressure retires optional leaves and unavailable required headroom refuses. The
  subject runs the product function with a recording image; SQLite decides the same questions from the committed
  policy as SQL and Ajv validates every committed row against its closed schema.
  Die Graph-Inventur läuft nur in tatsächlicher Obhut: aufgeschobene Obhut inventarisiert nie, erworbene genau einmal.

  @id-deferred-custody-performs-no-optional-inventory
  @level-quick
  @mode-differential
  Scenario: Deferred custody performs no optional-tree inventory
    Given the custody vectors shared://🎟️custody/🔣️.json
    When nonwaiting exclusive maintenance is deferred under pressure or in a healthy state
    Then no optional-tree inventory runs, nothing is retired and the graph rechecks once

  @id-healthy-or-boundary-state-is-a-no-op
  @level-quick
  @mode-differential
  Scenario: A healthy or exact low-water state inventories once and retires nothing
    Given the custody vectors shared://🎟️custody/🔣️.json
    When maintenance is acquired in a healthy state or exactly at the low-water mark
    Then the inventory runs once inside the custody and the result is a no-op

  @id-pressure-retires-optional-leaves-through-the-custody
  @level-quick
  @mode-differential
  Scenario: Pressure retires optional leaves through the actual custody
    Given the custody vectors shared://🎟️custody/🔣️.json
    When maintenance is acquired above the low-water mark or below the physical headroom
    Then one optional leaf is retired inside the custody and the result reports the retirement

  @id-unavailable-required-headroom-refuses
  @level-quick
  @mode-differential
  Scenario: Unavailable required headroom refuses
    Given the custody vectors shared://🎟️custody/🔣️.json
    When maintenance is acquired but nothing reclaimable can restore the required publication headroom
    Then the graph refuses with the original required publication headroom failure
