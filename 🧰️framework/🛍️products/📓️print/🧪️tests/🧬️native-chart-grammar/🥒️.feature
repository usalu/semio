@capability-viz-native-chart-grammar
@oracle-d3-scale
@comparison-viz-probe-v1
Feature: The native inferred chart grammar paints the geometry D3 computes
  Native chart inference emits TikZ, the pinned Tectonic compiles it, and the compiled probe records are
  read back. Every compilation of this case compares those records with values computed independently
  with D3 scales, shapes, hierarchies and geographic projections (CSS color, AJV and the physical
  equations where the grammar owns them). The adapter records each comparison of a compilation, so the
  subject role publishes what the compiled TeX painted and the oracle role publishes the independent value
  it was compared with.

  Eine kompilierte Probe des nativen Diagrammgrammatik-Kerns wird mit unabhaengig berechneten D3-Werten verglichen.

  @id-canonical-marks
  @level-long
  @mode-differential
  Scenario: All canonical marks consume authored scales and row channels
    Given the language-neutral native chart grammar vectors
    When native chart inference emits its TikZ and pinned Tectonic compiles the source
    Then every declared mark emits nonempty geometry
    And authored positions match independent D3 scales
    And ordinal fill, row opacity, stroke width and rotation reach painted geometry

  @id-detail-order-paths
  @level-long
  @mode-differential
  Scenario: Detail and order define independent paths
    Given two interleaved detail groups with descending source order
    When the native plot is compiled
    Then each ordered group emits its own path

  @id-continuous-color-midpoint
  @level-long
  @mode-differential
  Scenario: Continuous color scales interpolate named colors
    Given a continuous named-color scale
    When a midpoint is encoded as fill
    Then the painted color equals the independent D3 RGB midpoint

  @id-coordinate-systems
  @level-long
  @mode-differential
  Scenario: Every coordinate system consumes the same authored encodings
    Given the neutral coordinate frame, scale ranges, options and row
    When all seven coordinate systems are compiled with pinned Tectonic
    Then their geometry matches independent D3 scales, radial shapes and geographic projections

  @id-scale-controls
  @level-long
  @mode-differential
  Scenario: Authored scale controls reach the compiled scales
    Given authored linear, temporal, reversed, rounded, piecewise, Lab, HCL and OKLab scales and paint alpha
    When the scales are evaluated by the compiled probe
    Then every scale value matches the independent D3 scale and CSS color value
    And authored ticks and calendar ticks match D3 time ticks

  @id-theme-palette
  @level-long
  @mode-differential
  Scenario: Authored theme palettes wrap, reset and keep their brand colors
    Given a custom theme palette with named slots
    When the compiled theme is queried through its protected and expandable accessors
    Then every slot color and palette count matches the authored D3 ordinal palette

  @id-scale-fallbacks
  @level-long
  @mode-differential
  Scenario: Unknown scale values and absent positions follow authored fallbacks
    Given numeric, color, ordinal and temporal scales with authored unknown values and rows with absent positions
    When the compiled probe resolves them
    Then every fallback equals the independent D3 unknown value
    And nullable lines split into the D3 defined segments

  @id-network-family-order
  @level-long
  @mode-differential
  Scenario: Stock graph families keep their named node order
    Given stock and authored graph family rows with named groups
    When the network family is compiled
    Then node placement and group order match independent D3 point scales and sorting

  @id-guide-minor-ticks
  @level-long
  @mode-differential
  Scenario: Authored minor guide ticks are subdivisions of the major ticks
    Given an authored guide with major ticks and a subdivision count
    When the minor ticks are compiled
    Then their positions match the independent D3 linear scale

  @id-font-legend-financial
  @level-long
  @mode-differential
  Scenario: Font metrics, legends and financial marks follow their authored vectors
    Given the committed font metric, legend and financial vectors
    When each is compiled with pinned Tectonic
    Then font advances, legend slots and financial glyph geometry match independent D3 scales

  @id-native-emission
  @level-long
  @mode-differential
  Scenario: The Rust-emitted TikZ compiles to the same geometry
    Given the TikZ the native Rust emitter produced for the canonical chart, spatial and planar sources
    When pinned Tectonic compiles it
    Then every mark is painted and typed row values equal the independent D3 scale

  @id-neural-architecture-incidence
  @level-long
  @mode-differential
  Scenario: Declared neural architectures preserve directed incidence
    Given sixteen distinct architecture layer tables and explicit directed link records
    When canonical mutations replay their authored mode and link choices and native TikZ is compiled
    Then complete layer inventories, labels and directed endpoints match independent D3 placement
    And recurrence, adversarial branches and graph message incidence remain observable
    And explicit empty links draw no edges
    And invalid link arity or unknown visible units are refused before painting

  @id-exploded-assembly-defaults
  @level-long
  @mode-differential
  Scenario: Exploded assembly defaults distinguish omission and authored zero
    Given symmetric parts with omitted or explicit zero and positive explosion distances
    When bilingual themed inference output is compiled
    Then native bodies and leaders match independent D3 centroids and unit displacements
    And protected empty or known references are consumed
    And unknown engineering or molecule references are refused

  @id-graph-scalar-identities
  @level-long
  @mode-differential
  Scenario: Graph storage consumes scalar identities and rejects invalid references
    Given protected strings with preserved interior spaces and numerical or boolean node identities
    When canonical graph inference is compiled through the shared native graph store
    Then the complete declared node and edge inventories survive
    And empty, null, undefined or duplicate identities are refused
    And unknown directed edge endpoints are refused before layout

  @id-image-text-affine-alpha
  @level-long
  @mode-differential
  Scenario: Actual images and whole text marks obey authored transforms and alpha
    Given an asymmetric transparent raster and neutral rotation area aspect and opacity vectors
    When canonical mutation replay and inference output is compiled in both languages and themes
    Then actual image matrices alpha and intrinsic dimensions match D3 affine and Pillow metadata
    And whole text glyph origins advances and alpha match the same affine controls
    And all eight PDF text rendering modes respect separate fill and stroke alpha

  @id-plane-vector-paint
  @level-long
  @mode-differential
  Scenario: Authored plane vector paint controls reach actual PDF ink
    Given neutral plane vector render, language, opacity, color and physical width vectors
    When each stroke mutation is replayed, inverted and inferred through the canonical chart pipeline
    Then actual native PDF vector color, width and opacity match independent D3 values in both themes

  @id-plane-vector-rejections
  @level-long
  @mode-error
  Scenario: Plane vector fields reject geographic map controls
    Given a language-neutral schema for applicable plane lattice and paint controls
    When geographic projection or map frame fields are added through canonical mutation and replay
    Then inference rejects publication consistently with independent JSON Schema validation

  @id-flow-map-selectors
  @level-long
  @mode-error
  Scenario: Flow maps accept meaningful flow selectors and reject route-only controls
    Given neutral band, arrow, desire and migration flow selectors
    When a route interpolation mode, samples or stations is authored on a flow map
    Then canonical mutation and inference reject that inapplicable control consistently with JSON Schema

  @id-directed-neural-tips
  @level-long
  @mode-differential
  Scenario: Directed neural tips and recurrent bypasses remain visible
    Given language-neutral unit and block architectures with directed straight, bypass and recurrent incidence
    When canonical inference is compiled in both languages and themes
    Then independent D3 target-boundary intersections match actual clipped shaft endpoints
    And actual directed arrowhead polygons remain outside opaque target fills
    And authored cubic routes preserve their visible directed curve prefixes
    And stock caption glyph advances fit their independent layer slots without overlapping neighbors
    And authored implicit full and adjacent connections share the directed target-boundary guarantees

  @id-hive-orders
  @level-long
  @mode-differential
  Scenario: Authored hive ordering and radii reach native spoke bodies
    Given a schema-backed graph with unequal within-group degrees
    When canonical mutation, replay and inference publish index, name and degree orders
    Then actual PDF node centres match independent D3 sort and uniform-fit scales in both themes

  @id-genomic-windows
  @level-long
  @mode-differential
  Scenario: Authored genomic windows reach every accepted branch body
    Given schema-backed genomic tuples and coverage bins
    When canonical mutation and inference publish omitted, paired, single-axis and reversed windows
    Then actual PDF features, synteny, coverage and pileup widths match independent D3 scales in both themes

  @id-music-windows
  @level-long
  @mode-differential
  Scenario: Authored music windows reach note and envelope bodies
    Given schema-backed MIDI note tuples and sampled curves
    When canonical mutation and inference publish omitted or authored ranges
    Then actual PDF note corners, MIDI droplines and envelope vertices match independent D3 scales

  @id-meteogram-panels
  @level-long
  @mode-differential
  Scenario: Meteogram panels consume parent height and shared authored windows
    Given schema-backed temperature and rain series
    When canonical mutation and inference publish two heights and omitted, paired, single or reversed windows
    Then actual PDF panel vertices match independent D3 scales and a shared height budget

  @id-domain-scalar-identities
  @level-long
  @mode-differential
  Scenario: Canonical domain scalar identities preserve their authored types
    Given thirteen schema-backed literal strings and non-string ID or parent rows
    When canonical mutation, guarded replay, inverse and inference publish the actual scalar carriers
    Then literal scalar names and escaped carrier-looking strings match independent D3 hierarchy depths and sums
    And actual null, missing, boolean and numerical identities or non-string parents produce native Domain diagnostics

  @id-numerical-parent-aliasing
  @level-long
  @mode-differential
  Scenario: Numerical parents cannot alias literal string identities
    Given a root with string ID 7 and a child with numerical parent 7
    When canonical mutation, replay, inverse and inference preserve the two scalar types
    Then independent AJV refuses the non-string parent
    And the actual Domain compiler emits a hierarchy diagnostic before resolving ancestry

  @id-surface-windows
  @level-long
  @mode-differential
  Scenario: Surface bodies consume independently authored axes
    Given the neutral rainfall and sampled seismic records and explicit language and appearance choices
    When a canonical mutation selects the omitted, native-omitted, domain, range, both or reversed coordinate window
    And its diff is replayed, inverted, inferred and compiled with pinned Tectonic
    Then all rainfall rectangle corners match independent D3 scales
    And every seismic polyline vertex matches independent D3 scales and waveform samples
    And omitted windows retain reversed native defaults
    And input snapshots remain unchanged

  @id-physics-windows
  @level-long
  @mode-differential
  Scenario: A native trajectory respects its authored domain
    Given projectile, orbital and phase-space trajectories with independently specified physical parameters
    And an omitted, ascending, reversed or default-equal x domain
    When canonical mutation, replay, inversion and inference produce the preset
    And the actual native chart is compiled in English light and German dark themes
    Then every painted trajectory vertex matches independent physical equations and D3 scales
    And omitted windows retain the native auto-fit padding

  @id-surface-ranges
  @level-long
  @mode-differential
  Scenario: Authored windows map native seismogram and river vertices
    Given a linear ground-motion signal or a three-point river profile
    And the authored SemioT signal samples 401 vertices from zero to sixteen seconds
    And an omitted, authored, reversed, default-equal, or combined physical range
    When canonical mutation, replay, inversion, and inference compile in English light and German dark
    Then omitted ranges retain the native automatic fit
    And every authored pair including -6,2 remains effective
    And the actual marked PDF body vertices match independent D3 scales
    And the source snapshots and neutral fixture remain unchanged

  @id-diagram-spatial-planning
  @level-long
  @mode-differential
  Scenario: Diagram, spatial grouping and planning controls reach painted geometry
    Given the committed diagram, spatial group and planning control vectors and the family customizations
    When each control is mutated and compiled with pinned Tectonic
    Then painted node, edge, group and bar geometry matches independent D3 values

  @id-scientific-controls
  @level-long
  @mode-differential
  Scenario: Scientific chart controls, windows, modes and admissions reach painted geometry
    Given the committed scientific control, canvas, mode, record, relation style, density, logo and radar vectors
    When each control is mutated and compiled with pinned Tectonic
    Then painted geometry matches independent D3 scales and physical values
    And inapplicable scalar and mode combinations are refused consistently

  @id-process-domain-controls
  @level-long
  @mode-differential
  Scenario: Process, thermodynamic, timeline, list, hull and domain controls reach painted geometry
    Given the committed process, critical path, thermodynamic, timeline, hull, seating, caption, biofabric and placement vectors
    When each control is mutated and compiled with pinned Tectonic
    Then painted geometry matches independent D3 values
    And token publication keeps its authored paints

  @id-geo-spatial-data
  @level-long
  @mode-differential
  Scenario: Geographic palettes, spatial data, contours and planar maps match D3
    Given the committed nice-scale, geographic palette, spatial data, contour boundary and planar map vectors
    When each is compiled with pinned Tectonic
    Then scale options, palette colors, spatial geometry and planar projections match independent D3 values
