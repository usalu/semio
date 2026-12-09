@capability-tui-status-roles
@oracle-tui-status-roles-colord
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Status Roles And Glyphs
  Tasks, rows and tabs report their state as a glyph and a colour role instead of bracketed text, so a
  tab never changes its length when its state changes and the colour is legible in both appearances.

  THE REFERENCE is `colord` with its accessibility plugin for the WCAG contrast ratio and `string-width`
  for the cells of a glyph. The theme computes its colours from the shared styling tokens, so the oracle
  reads the colour pairs and the glyphs the Rust subject draws from the raw bytes of the subject run and
  measures them on its own: the ratio of every pair, the cells of every glyph and the ASCII range of the
  ASCII repertoire. The status table, the spinner frames and the appearance switch are specification
  vectors of `shared://🚦️status-roles/🔣️.json`, which the oracle role answers.

  @id-status-contrast
  @level-fundamental
  @mode-differential
  Scenario: Every status role is legible on every chrome surface
    Given the dark and the light appearance
    When success, warning, danger and info are drawn on the base, window, pane and panel surfaces
    Then every pair has a WCAG contrast ratio of at least 4.5 to 1, as colord measures it

  @id-status-roles-distinct
  @level-fundamental
  @mode-differential
  Scenario: The four status colours stay distinct from each other
    Given the dark and the light appearance
    When the colours of success, warning, danger and info are compared
    Then no two of them are the same colour

  @id-reference-contrast
  @level-fundamental
  @mode-differential
  Scenario: The WCAG reference pairs measure the published ratios
    Given the reference pairs of shared://🚦️status-roles/🔣️.json
    When black on white and 767676 on white are measured
    Then the ratios are 21 and 4.54, and the luminance of white is 1 and of black is 0

  @id-text-contrast
  @level-fundamental
  @mode-differential
  Scenario: The default text colours meet their contrast on the declared surfaces
    Given the text colour roles and surfaces of shared://🚦️status-roles/🔣️.json
    When foreground, muted, accent and status text are drawn on the six surfaces and the accent, active and hover pairs on their roles
    Then every pair meets its declared minimum contrast, as colord measures it

  @id-glyph-cells
  @level-fundamental
  @mode-differential
  Scenario: A status is one cell wide in every glyph repertoire
    Given the unicode and the ascii glyph set
    When each status and each chrome symbol is measured
    Then it is exactly one cell wide as string-width measures it and the ascii set contains only printable ASCII

  @id-running-spinner
  @level-quick
  @mode-conformance
  Scenario: The running status spins and every other status holds still
    Given the running status and the spinner vectors of shared://🚦️status-roles/🔣️.json
    When eight ticks pass
    Then the four spinner frames are shown in order and repeat and the success status shows one glyph at every tick

  @id-status-table
  @level-fundamental
  @mode-conformance
  Scenario: Statuses map to the shared roles and glyphs
    Given the status table of shared://🚦️status-roles/🔣️.json
    When each status is asked for its role and its unicode glyph
    Then the role and glyph equal the table

  @id-appearance-switch
  @level-quick
  @mode-conformance
  Scenario: The appearance can change without losing the glyph repertoire
    Given a theme with the ascii glyph set
    When the appearance switches from dark to light
    Then the glyph set is still ascii, the appearance is light and the ellipsis is the tilde
