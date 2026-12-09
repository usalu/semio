@capability-tui-incremental-render
@oracle-tui-incremental-render-pyte
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Incremental terminal patches equal a full repaint
  `Tui::render` repaints only what changed and `Tui::render_full` repaints everything. Applied to a terminal emulator, the
  incremental patches must leave the same screen as the full repaint after every step of a seeded random sequence of scene,
  pointer, key, overlay, layout and resize mutations. The committed parameters live in
  `shared://🎞️render-equivalence/🔣️.json`.

  THE REFERENCE is pyte, a VT100 and xterm screen emulator with its own parser. The Rust subject hands every patch and every
  full repaint to the oracle as raw bytes; pyte replays them into screens of its own and compares the cells (character,
  foreground and background), so the equivalence is judged by an emulator that shares no code with the diff and patch emitter
  or with the owned VT interpreter. pyte stops drawing a text run at a scalar that has no width of its own, such as a variation
  selector or a zero width joiner, so the sequences it replays draw text without them; the owned interpreter replays the full
  vocabulary in the first scenario.

  @id-incremental-equals-full
  @level-fundamental
  @mode-conformance
  Scenario: Applying incremental patches reproduces the full repaint after every mutation
    Given 64 seeded random mutation sequences of 80 steps over a dashboard-shaped scene, drawn with the full vocabulary
    When each step renders incrementally and the same scene renders in full on a fresh screen
    Then both screens of the owned VT interpreter and both engine frames are identical
    And the same input produces the same signals in both engines

  @id-incremental-equals-full-emulated
  @level-fundamental
  @mode-differential
  Scenario: A reference emulator shows the incremental patches and the full repaint as the same screen
    Given 24 seeded random mutation sequences of 80 steps over a dashboard-shaped scene, drawn without variation selectors and joiners
    When every patch and every sixteenth full repaint are replayed in pyte
    Then pyte and the owned VT interpreter both find the incremental screen identical to the full repaint

  @id-mutation-after-first-frame
  @level-quick
  @mode-differential
  Scenario: A mutation after the first frame produces a patch and a quiet frame produces none
    Given a scene rendered once
    When a node's text changes three times
    Then every change yields a patch that names the new text and shows it on the emulated screen
    And the next render is empty

  @id-minimal-patch
  @level-quick
  @mode-differential
  Scenario: A one-cell change does not re-emit the frame
    Given a rendered list
    When one row gains a mark
    Then the patch is under a quarter of the size of the full frame
    And the emulated screen changes only on the rows of the mark

  @id-stale-patch-detected
  @level-quick
  @mode-differential
  Scenario: The comparison fails when an incremental patch is lost
    Given the seeded sequences of `shared://🎞️render-equivalence/🔣️.json` where the first non-empty patch never reaches the screen
    When the screens are compared after every following checkpoint
    Then both emulators find the first checkpoint at which the lost patch shows

  @id-scalar-width-default
  @level-quick
  @mode-conformance
  Scenario: The engine measures scalars by default so emulators that count scalars stay aligned
    Given a text line with variation selectors on a scalar-counting emulator
    When the engine paints it and the width mode changes to clusters
    Then the engine frame and the owned VT interpreter agree where every glyph sits and the change repaints in full

  @id-combining-marks-survive
  @level-quick
  @mode-differential
  Scenario: Scalar width rendering preserves combining marks
    Given the texts of `shared://🎞️render-equivalence/🔣️.json` with combining marks, wide letters and a Hebrew point
    When the cell buffer paints them in scalar width mode and emits the ANSI patch
    Then pyte shows each text in as many cells as the buffer reported and the patch names the whole text
