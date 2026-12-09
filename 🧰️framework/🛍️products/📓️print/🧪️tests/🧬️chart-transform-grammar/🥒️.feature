@capability-viz-chart-transform-grammar
@oracle-d3-array
@comparison-viz-probe-coarse-v1
Feature: Schema transform inference through the native print grammar equals independent d3 computations
  Every authored transform produces, in the pinned TeX engine, the same column values as an independent computation by d3-array, d3-shape and d3-regression.

  @id-all-transform-kinds
  @level-long
  @mode-differential
  Scenario: All seventeen schema transform kinds
    Given the neutral JSON tables and authored transformations
    When the LaTeX inference grammar evaluates each transformation
    Then every output column equals its independent reference
