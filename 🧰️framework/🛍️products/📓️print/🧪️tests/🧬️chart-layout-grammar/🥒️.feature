@capability-viz-chart-layout-grammar
@oracle-d3-array
@comparison-viz-probe-coarse-v1
Feature: Authored native layout geometry equals independent d3 geometry
  Every authored layout consumes its table in place in the pinned TeX engine and publishes numeric columns the plot grammar consumes. d3-array, d3-shape, d3-hierarchy, d3-force, d3-geo, d3-delaunay, d3-hexbin, d3-sankey, d3-chord, d3-contour and dagre compute the same geometry independently.

  @id-all-layout-kinds
  @level-long
  @mode-differential
  Scenario: All layout kinds consume authored tables in place
    Given neutral authored tables and options for all twenty-four chart layouts
    When canonical native layout inference compiles with the pinned TeX engine
    Then every layout publishes numeric columns consumable by the plot grammar
    And independent D3 produces the same numeric geometry

  @id-layout-customization
  @level-long
  @mode-differential
  Scenario: Authored customization reaches the numerical native owners
    Given eighteen neutral scenarios varying centers, radii, rotations, padding, graph controls, selectors, raster controls and reflections
    When their native layouts compile in place
    Then independent D3 and dagre produce the same customized geometry
