@capability-viz-inferred-layer-pipeline
@oracle-d3-array
@comparison-viz-probe-v1
Feature: Inferred visualization layer data equals independent d3 computations
  Authored table transformations and layout options are resolved by the chart inference, deterministically and without mutating the authored chart snapshot. d3-array, d3-shape, d3-hierarchy, d3-force, d3-geo, d3-delaunay, d3-hexbin, d3-sankey, d3-chord, d3-contour and d3-regression compute the same tables independently.

  @id-declarative-transforms
  @level-quick
  @mode-differential
  Scenario Outline: Declarative transforms match independent numerical oracles
    Given a named visualization table and a declared <id> transformation
    When its layer data is inferred without mutating the chart snapshot
    Then its projected output agrees with the corresponding independent oracle
    Examples:
      | id         |
      | filter     |
      | sort       |
      | group      |
      | aggregate  |
      | rollup     |
      | summary    |
      | fold       |
      | pivot      |
      | join       |
      | window     |
      | normalize  |
      | cumulative |
      | quantile   |
      | bin        |
      | stack      |
      | kde        |
      | regression |

  @id-layout-determinism
  @level-quick
  @mode-differential
  Scenario Outline: Layout algorithms produce deterministic geometry
    Given a visualization layer with the <id> layout and explicit options
    When its table is inferred twice
    Then both inferred tables are equal and the authored table is unchanged
    And its numerical projection agrees with the registered independent oracle
    Examples:
      | id         |
      | stack      |
      | bin        |
      | hexbin     |
      | beeswarm   |
      | jitter     |
      | pie        |
      | arc        |
      | chord      |
      | sankey     |
      | alluvial   |
      | treemap    |
      | partition  |
      | pack       |
      | force      |
      | tree       |
      | cluster    |
      | dag        |
      | bundling   |
      | voronoi    |
      | delaunay   |
      | hull       |
      | contour    |
      | density    |
      | projection |

  @id-invalid-computations
  @level-quick
  @mode-error
  Scenario: Invalid authored computations become diagnostics
    Given a transformation with an unknown kind or an absent required column
    When its layer table is inferred
    Then computation reports the invalid kind or column instead of silently ignoring it
