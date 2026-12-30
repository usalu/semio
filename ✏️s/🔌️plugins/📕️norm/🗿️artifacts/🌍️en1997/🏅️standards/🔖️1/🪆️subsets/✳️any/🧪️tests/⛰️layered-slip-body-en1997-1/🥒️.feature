@capability-en1997-1-layered-slip-body
@oracle-en1997-1-layered-slip-body
@comparison-numerical-v1
Feature: EN 1997 slip circle and extruded slip body in layered ground
  One slip circle of a committed document is evaluated without slices: the simplified Bishop factor F_2D as an integral over the
  layers it cuts (GEO-3 factors), and the gain of the two end faces 2 * integral(c_d * rho dA) / (R * integral(W sin alpha) * B)
  with the cohesion of the layer at every point. `plane` is 1 / F_2D and `extruded` 1 / (F_2D + gain), under the less favourable
  water table; `gain` is the difference of the factors. The entered cases use the circle of the document, the searched cases a
  stated circle, such as a regular search finds it. The extruded body is our own simplification and not stated in EN 1997-1; friction on the end faces is
  left out. The Rust checks are compared with the same numbers in `🧬️schema/🧪️tests/⚖️compliance/🌐️entity-check-laws`.

  @id-published-example
  @level-quick
  @mode-differential
  Scenario Outline: Slip body <quantity> of worked example <example>
    Given the worked example "<example>" with its published inputs
    When the quantity "<quantity>" is evaluated
    Then it equals <expected> within relative tolerance <tolerance>
    Examples:
      | id | example | quantity | expected | tolerance |
      | homogeneous-entered-plane | homogeneous-entered | plane | 0.321657366 | 0.000001 |
      | homogeneous-entered-gain | homogeneous-entered | gain | 0.125803002 | 0.000001 |
      | homogeneous-entered-extruded | homogeneous-entered | extruded | 0.309147567 | 0.000001 |
      | homogeneous-failing-entered-plane | homogeneous-failing-entered | plane | 1.231942059 | 0.000001 |
      | homogeneous-failing-entered-gain | homogeneous-failing-entered | gain | 0.000000000 | 0.000001 |
      | homogeneous-failing-entered-extruded | homogeneous-failing-entered | extruded | 1.231942059 | 0.000001 |
      | layered-entered-plane | layered-entered | plane | 0.299085326 | 0.000001 |
      | layered-entered-gain | layered-entered | gain | 0.069440011 | 0.000001 |
      | layered-entered-extruded | layered-entered | extruded | 0.293000156 | 0.000001 |
      | favourable-entered-plane | favourable-entered | plane | 0.329129077 | 0.000001 |
      | favourable-entered-gain | favourable-entered | gain | 0.000000000 | 0.000001 |
      | favourable-entered-extruded | favourable-entered | extruded | 0.329129077 | 0.000001 |
      | favourable-searched-plane | favourable-searched | plane | 5.783800958 | 0.000001 |
      | favourable-searched-gain | favourable-searched | gain | 0.000000000 | 0.000001 |
      | favourable-searched-extruded | favourable-searched | extruded | 5.783800958 | 0.000001 |
      | showcase-entered-plane | showcase-entered | plane | 0.351950155 | 0.000001 |
      | showcase-entered-gain | showcase-entered | gain | 0.603079600 | 0.000001 |
      | showcase-entered-extruded | showcase-entered | extruded | 0.290327082 | 0.000001 |
      | showcase-searched-plane-plane | showcase-searched-plane | plane | 0.844536023 | 0.000001 |
      | showcase-searched-plane-gain | showcase-searched-plane | gain | 1.250695580 | 0.000001 |
      | showcase-searched-plane-extruded | showcase-searched-plane | extruded | 0.410715115 | 0.000001 |
      | showcase-searched-body-plane | showcase-searched-body | plane | 0.730293559 | 0.000001 |
      | showcase-searched-body-gain | showcase-searched-body | gain | 0.646466265 | 0.000001 |
      | showcase-searched-body-extruded | showcase-searched-body | extruded | 0.496086220 | 0.000001 |
      | plane-fails-searched-plane-plane | plane-fails-searched-plane | plane | 1.208707905 | 0.000001 |
      | plane-fails-searched-plane-gain | plane-fails-searched-plane | gain | 0.898390521 | 0.000001 |
      | plane-fails-searched-plane-extruded | plane-fails-searched-plane | extruded | 0.579468191 | 0.000001 |
      | plane-fails-searched-body-plane | plane-fails-searched-body | plane | 1.142193006 | 0.000001 |
      | plane-fails-searched-body-gain | plane-fails-searched-body | gain | 0.711659015 | 0.000001 |
      | plane-fails-searched-body-extruded | plane-fails-searched-body | extruded | 0.630053108 | 0.000001 |
