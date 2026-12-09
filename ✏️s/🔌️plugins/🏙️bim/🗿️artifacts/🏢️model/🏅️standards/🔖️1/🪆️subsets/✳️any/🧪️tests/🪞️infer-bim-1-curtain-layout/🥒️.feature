@capability-bim-1-infer
@oracle-bim-1-numpy-curtain-layout
@comparison-floating-point-v1
Feature: Infer the resolved extent, the cell grid and the panel overrides of every curtain wall and audit them with numpy
  `s.bim.model@1` stores a curtain wall as an axis, a base offset, a top constraint, an optional grid rule per direction and a curtain wall type that carries the grid rules of both
  directions and the default panel. `🪞️curtain-layout` resolves, for every curtain wall, the base and top `z` from its storey, the length of its axis, the edges of its cells in
  both directions and the panel overrides that address them. A grid rule is either equal cells of about a spacing (`ceil(extent / spacing - 1e-9)` of them, at least one) or
  explicit lines, of which only those strictly inside the open extent and not repeated are kept; the others are reported as ignored. The wall's own rule wins over the rule of its
  type. An override outside the grid is stray, an override that addresses a cell an earlier id already holds is repeated, and the rest are ordered by row, column and id.
  The oracle is `🐍️.py` in this directory. It reproduces the table from the committed snapshots alone: `numpy` lays the edges out (`ceil`, `linspace`, `sort`), the length of the
  axis is the closed form of its line or arc, and the committed expectation is written by that file, never by hand.

  @id-curtain-layout
  @level-quick
  @mode-differential
  Scenario: Spacing grids, explicit lines over a type, panel overrides with a stray one and a short wall resolve to their cells
    Given the committed curtain wall case shared://💡️inferences/🧊️element-solids/🏬️curtain-grid/🔣️.json
    And the committed curtain panel override case shared://💡️inferences/🧊️element-solids/🪟️curtain-overrides/🔣️.json
    When the curtain layout of every curtain wall is inferred
    Then every layout equals the table shared://💡️inferences/🪞️curtain-layout/🔣️.json
