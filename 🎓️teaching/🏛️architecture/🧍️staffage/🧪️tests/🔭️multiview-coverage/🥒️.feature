@capability-staffage-multiview-coverage
@oracle-shapely-svgelements-scipy-staffage-multiview-coverage
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Every staffage is covered in the side elevation, the front elevation and the plan for every scale, mode, pose, clip instant and transition
  The coverage matrix enumerates asset × scale (the four presets, the ends of every valid range, every declared key, every alternative) × viewpoint (elevation, front, plan) × mode
  (dark line, dark solid, light line, light solid, thermal, forces, moments). Every cell is ok, declared unavailable with a complete reason, or fail. A cell that no runner produced is a failure.
  The frame is left-handed: x ahead, y up, z left. The side elevation is seen from the asset's right, the front from ahead (paper x = z), the plan from above (paper up = z).
  All views of one instant come from one evaluated state. Scale maps metres to paper millimetres only: mm = m · 1000 / denominator.

  THE REFERENCES are third-party: svgelements recomputes the bounds of exported SVG paths and of hatched areas, scipy the Hausdorff distance of derived-view detection, shapely the gap of the printability vector, the distance of an anchor to drawn shapes and the extents of bone shapes.

  @id-universe-of-cells
  @level-quick
  @mode-differential
  Scenario: The coverage enumerates the universe from the declarations: four presets, band edges, alternatives, three viewpoints, seven modes
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then enumerates the universe from the declarations: four presets, band edges, alternatives, three viewpoints, seven modes

  @id-missing-cell-fails
  @level-quick
  @mode-differential
  Scenario: The coverage reports a cell no runner produced as the failure cell-missing
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then reports a cell no runner produced as the failure cell-missing

  @id-clip-instants
  @level-quick
  @mode-differential
  Scenario: The coverage samples clips at keyframes, mid-transitions, extremes, start, end and at least eight uniform instants, sixteen for long clips
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then samples clips at keyframes, mid-transitions, extremes, start, end and at least eight uniform instants, sixteen for long clips

  @id-pose-pairs
  @level-quick
  @mode-differential
  Scenario: The coverage pairs every pose with the rest pose and three seeded random pairs, identically in every run
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then pairs every pose with the rest pose and three seeded random pairs, identically in every run

  @id-mutated-sample-figure
  @level-quick
  @mode-differential
  Scenario: The coverage classifies a mutated sample figure: declared unavailable, undecided scale, missing front view
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then classifies a mutated sample figure: declared unavailable, undecided scale, missing front view

  @id-known-dimensions
  @level-quick
  @mode-differential
  Scenario: The coverage projects known dimensions to the paper at 1:50 and 1:200 in the three views with the handed camera bases
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then projects known dimensions to the paper at 1:50 and 1:200 in the three views with the handed camera bases

  @id-catalog-dimensions
  @level-quick
  @mode-differential
  Scenario: The coverage keeps the real dimensions of catalog assets on the paper in every view (mm = m · 1000 / denominator)
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then keeps the real dimensions of catalog assets on the paper in every view (mm = m · 1000 / denominator)

  @id-held-object-side
  @level-quick
  @mode-differential
  Scenario: The coverage places an asymmetric held object on the side of its hand in every view (left is +z: paper right in the front, up in the plan)
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then places an asymmetric held object on the side of its hand in every view (left is +z: paper right in the front, up in the plan)

  @id-planted-contacts
  @level-quick
  @mode-differential
  Scenario: The coverage keeps planted contacts still and advances the root as one state in the three views
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then keeps planted contacts still and advances the root as one state in the three views

  @id-loop-time
  @level-quick
  @mode-differential
  Scenario: The coverage continues the loop with an absolute time and the clip phase: the same pose per cycle, the root advanced by whole cycles
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then continues the loop with an absolute time and the clip phase: the same pose per cycle, the root advanced by whole cycles

  @id-thermal-emitters
  @level-quick
  @mode-differential
  Scenario: The coverage moves thermal emitters with the body and persists the transport as one analysis across the three views
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then moves thermal emitters with the body and persists the transport as one analysis across the three views

  @id-analysis-magnitudes
  @level-quick
  @mode-differential
  Scenario: The coverage reads one magnitude per region and member across the three views for thermal, forces and moments
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then reads one magnitude per region and member across the three views for thermal, forces and moments

  @id-analysis-cue
  @level-quick
  @mode-differential
  Scenario: The coverage gives every analysis mode a colour-independent cue (hatch pattern or dash) in every viewpoint under the default options
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then gives every analysis mode a colour-independent cue (hatch pattern or dash) in every viewpoint under the default options

  @id-thermal-legend
  @level-quick
  @mode-differential
  Scenario: The coverage states in the thermal legend that a value within 35 % of the centre is drawn unhatched, so the unhatched state is itself the cue
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then states in the thermal legend that a value within 35 % of the centre is drawn unhatched, so the unhatched state is itself the cue

  @id-out-of-plane-load
  @level-quick
  @mode-differential
  Scenario: The coverage carries an out-of-plane force and moment through the state to the front and plan force views
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then carries an out-of-plane force and moment through the state to the front and plan force views

  @id-printable-gap
  @level-quick
  @mode-differential
  Scenario: The coverage measures the minimum printable gap against the print profile at 1:200 and reports it honestly
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then measures the minimum printable gap against the print profile at 1:200 and reports it honestly

  @id-coarse-pen-scan
  @level-quick
  @mode-differential
  Scenario: The coverage never draws a coarse view whose pen is below the profile: the resolver and an independent stroke scan agree
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then never draws a coarse view whose pen is below the profile: the resolver and an independent stroke scan agree

  @id-stateless-switching
  @level-quick
  @mode-differential
  Scenario: The coverage switches views repeatedly and scrubs in any order without changing a pixel of a time or a view
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then switches views repeatedly and scrubs in any order without changing a pixel of a time or a view

  @id-deterministic-exports
  @level-quick
  @mode-differential
  Scenario: The coverage exports deterministic bytes: SVG, PDF and DXF of two independent runs are identical in every viewpoint
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then exports deterministic bytes: SVG, PDF and DXF of two independent runs are identical in every viewpoint

  @id-export-file-names
  @level-quick
  @mode-differential
  Scenario: The coverage names and writes the export files of the three viewpoints uniquely and identically in two CLI runs
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then names and writes the export files of the three viewpoints uniquely and identically in two CLI runs

  @id-svg-bounds
  @level-quick
  @mode-differential
  Scenario: The coverage matches an independent SVG parser: svgelements bounds equal the scene bounds of every viewpoint
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then matches an independent SVG parser: svgelements bounds equal the scene bounds of every viewpoint

  @id-paper-box
  @level-quick
  @mode-differential
  Scenario: The coverage measures the paper box from the fills and the outline runs of the shapes, as an independent SVG parser does
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then measures the paper box from the fills and the outline runs of the shapes, as an independent SVG parser does

  @id-unfilled-catalog-asset
  @level-quick
  @mode-differential
  Scenario: The coverage finds the catalog asset whose outermost part is unfilled at its dimensions on the paper
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then finds the catalog asset whose outermost part is unfilled at its dimensions on the paper

  @id-d18-tie
  @level-quick
  @mode-differential
  Scenario: The coverage decides a difference that equals the D18 tolerance in whole micrometres: one verdict in metres and on the paper of every scale, as exact rational arithmetic gives it
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then decides a difference that equals the D18 tolerance in whole micrometres: one verdict in metres and on the paper of every scale, as exact rational arithmetic gives it

  @id-blank-outline
  @level-quick
  @mode-differential
  Scenario: The coverage counts a shape drawn as an unfilled outline as drawn in every line, solid and thermal mode, as svgelements finds its outline, and names a shape without pen
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then counts a shape drawn as an unfilled outline as drawn in every line, solid and thermal mode, as svgelements finds its outline, and names a shape without pen

  @id-blank-symbol
  @level-quick
  @mode-differential
  Scenario: The coverage finds the catalog symbol drawn as an unfilled outline drawn in all three views and reads the pen of the symbol
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then finds the catalog symbol drawn as an unfilled outline drawn in all three views and reads the pen of the symbol

  @id-anchor-landmarks
  @level-quick
  @mode-differential
  Scenario: The coverage accepts an anchor on the shapes of its bone or of a descendant bone and reports one on an ancestor, on another branch or in the air, at shapely's distance
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then accepts an anchor on the shapes of its bone or of a descendant bone and reports one on an ancestor, on another branch or in the air, at shapely's distance

  @id-bone-sync
  @level-quick
  @mode-differential
  Scenario: The coverage holds the hard per-bone tier for a shape and its twin of the same id and reports different parts and groups as group-drift, at shapely's extents
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then holds the hard per-bone tier for a shape and its twin of the same id and reports different parts and groups as group-drift, at shapely's extents

  @id-catalog-landmarks
  @level-quick
  @mode-differential
  Scenario: The coverage clears the catalog assets whose contacts are bound to the frame above a wheel or whose bone draws two different parts
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then clears the catalog assets whose contacts are bound to the frame above a wheel or whose bone draws two different parts

  @id-member-diagram-hatch
  @level-quick
  @mode-differential
  Scenario: The coverage hatches the area and the line-of-sight ring of every strong member diagram by its sign, in the bending-moment, shear and axial diagrams, as svgelements finds them
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then hatches the area and the line-of-sight ring of every strong member diagram by its sign, in the bending-moment, shear and axial diagrams, as svgelements finds them

  @id-unhatched-legend
  @level-quick
  @mode-differential
  Scenario: The coverage applies one unhatched-legend rule to the thermal, forces and moments modes
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then applies one unhatched-legend rule to the thermal, forces and moments modes

  @id-moments-catalog-assets
  @level-quick
  @mode-differential
  Scenario: The coverage pins one catalog asset of each kind in the moments mode: a strong diagram that is hatched, and a figure without a strong member whose legend states the unhatched share
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then pins one catalog asset of each kind in the moments mode: a strong diagram that is hatched, and a figure without a strong member whose legend states the unhatched share

  @id-generator-crash
  @level-quick
  @mode-differential
  Scenario: The coverage names a crash and a timeout inside one asset as failures of every cell with the message, never as cell-missing
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then names a crash and a timeout inside one asset as failures of every cell with the message, never as cell-missing

  @id-generator-records
  @level-quick
  @mode-differential
  Scenario: The coverage writes one record per asset, resumes past finished assets, reruns a changed asset and merges the shards of separate invocations, readable by an independent JSON parser
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then writes one record per asset, resumes past finished assets, reruns a changed asset and merges the shards of separate invocations, readable by an independent JSON parser

  @id-generator-streaming
  @level-quick
  @mode-differential
  Scenario: The coverage reads single documents instead of the whole catalog and merges asset by asset into the matrix of all cells at once, readable by an independent JSON parser
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then reads single documents instead of the whole catalog and merges asset by asset into the matrix of all cells at once, readable by an independent JSON parser

  @id-scan-findings
  @level-quick
  @mode-differential
  Scenario: The coverage reports every finding of one asset with its code, pose, scale, views, bone, anchor and delta, and counts them per family
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then reports every finding of one asset with its code, pose, scale, views, bone, anchor and delta, and counts them per family

  @id-scan-clean-asset
  @level-quick
  @mode-differential
  Scenario: The coverage finds the catalog asset with the unfilled outermost part clean
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then finds the catalog asset with the unfilled outermost part clean

  @id-derived-views
  @level-quick
  @mode-differential
  Scenario: The coverage flags a copied, mirrored, rotated or scaled elevation as front or plan and keeps handcrafted outlines
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then flags a copied, mirrored, rotated or scaled elevation as front or plan and keeps handcrafted outlines

  @id-derived-tie
  @level-quick
  @mode-differential
  Scenario: The coverage decides a distance at the threshold in whole millionths of the longest side: a tie is two drawings whatever the binary rounding, one millionth less is a copy (D55)
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then decides a distance at the threshold in whole millionths of the longest side: a tie is two drawings whatever the binary rounding, one millionth less is a copy (D55)

  @id-allowlists
  @level-quick
  @mode-differential
  Scenario: The coverage allows a band copy for one asset, view and named bands and an in-band view for one asset and view, each only with a reason in English and German
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then allows a band copy for one asset, view and named bands and an in-band view for one asset and view, each only with a reason in English and German

  @id-allowlist-fixture
  @level-quick
  @mode-differential
  Scenario: The coverage keeps the allowlists of the fixture well-formed: catalog assets, authored bands and a reason in both languages
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then keeps the allowlists of the fixture well-formed: catalog assets, authored bands and a reason in both languages

  @id-hausdorff-transforms
  @level-quick
  @mode-differential
  Scenario: The coverage matches scipy: the Hausdorff distance under every candidate transform
    Given the declarations, vectors and catalog assets of the case
    When the matrix engine, the checks or the writers run
    Then matches scipy: the Hausdorff distance under every candidate transform
