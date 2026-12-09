@capability-dashboard-controls
@oracle-dashboard-ajv-controls
@comparison-ordered-json-v1
Feature: Native Dashboard Keyboard Controls
  The terminal delivers bytes; the dashboard decodes them into keys and the keymap names the action of each key.
  The prefix key is the only key a running terminal does not receive, and a long notice takes room from the footer
  hints by cell width.

  THE REFERENCE is Node readline for the decoding of terminal bytes, Ajv for the shipped keymap and the footer hint
  fixture against their schemas, and Bun's own string width for the cells of every hint and notice. The subject is the
  ANSI parser of the terminal UI crate with the keymap spelling of the dashboard keys and its hint fitting. The
  vectors are committed data shared with the Rust unit tests: shared://⌨️controls/🔣️.json and
  shared://⌨️footer-hints/🔣️.json (both).

  @id-leader-key-opens-settings
  @level-fundamental
  @mode-differential
  Scenario: A portable control key opens optional settings
    Given the shared native keyboard input vectors shared://⌨️controls/🔣️.json
    When the terminal receives Ctrl B followed by p
    Then Ctrl B opens the controls and p opens optional settings
    And the input projection matches Node readline independently

  @id-unicode-survives-decoding
  @level-fundamental
  @mode-differential
  Scenario: Unicode input survives terminal decoding
    Given the same shared vectors contain UTF-8 Ü shared://⌨️controls/🔣️.json
    When Rust and Node independently decode the input
    Then both project the same character without a control modifier

  @id-notice-takes-room-from-hints
  @level-fundamental
  @mode-differential
  Scenario: A long notice takes room from the footer hints
    Given a footer row with several key hints and a notice of the status shared://⌨️footer-hints/🔣️.json
    When the notice grows from nothing to longer than the row
    Then the leading hints that still fit whole stay in order and the notice keeps up to two thirds of the row
    And every shared case is reproduced by an independent cell-width computation
