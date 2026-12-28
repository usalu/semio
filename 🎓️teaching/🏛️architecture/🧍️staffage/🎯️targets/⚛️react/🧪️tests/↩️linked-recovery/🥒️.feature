Feature: Recover a local playground after accepting a linked composition
  Scenario: Undo the accepted composition across reload
    Given a locally saved playground with a walking commuter
    When I accept a linked playground with a cyclist
    And I reload the application
    Then Undo restores the walking commuter playground
    And Redo restores the cyclist playground

  Scenario: Preserve newer work made in a second tab
    Given I have accepted a linked playground over a saved local playground
    And another tab has edited the accepted playground
    When a stale Undo request is committed
    Then the newer playground remains unchanged
    And the earlier local playground remains available for explicitly described recovery

  Scenario: Preserve recovery across journal compaction
    Given I have accepted a linked playground over a saved local playground
    When enough unrelated preferences events are committed to compact the journal
    And I reload the application
    Then the earlier local playground remains available for recovery

  Scenario: Preserve ordinary edits after accepting a link
    Given I have accepted a linked playground over a saved local playground
    When I edit the linked playground and reload
    Then recovery does not silently replace the edited playground
    And the earlier local playground remains available for explicitly described recovery
