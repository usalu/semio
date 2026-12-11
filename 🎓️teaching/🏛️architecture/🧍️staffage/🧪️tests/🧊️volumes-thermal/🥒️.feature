@capability-staffage-volumes-thermal
@oracle-trimesh-staffage-volumes-thermal
@comparison-ordered-json-v1
Feature: The thermal area of a region is the outer area of the union of its own solids
  `volumes-thermal-coverage` compares `areaM2` of a region with the outer surface of the union of the region's own outermost-layer solids (C29): faces between solids of the same region and faces declared `sectionFaces`
  (also on a `{ of }` thermal reference) are left out, faces covered by other regions, a contact plane or a support stay in, a hidden region counts its full mesh area, and two solids of one region that meet within a fifth
  of the smallest feature, as two tessellations of one curved surface do, are touching. A region smaller than six squared features is left out of the total of the coarse scales on both sides (C21).

  THE REFERENCES are the hand-computed areas of a ring around a disc and trimesh surface samples (`🐍️.py`) fed with the very triangles of the kernel.

  @id-ring-disc-seam
  @level-quick
  @mode-differential
  Scenario: A disc in a ring of one region leaves no seam whatever the tessellation
    Given a ring and a disc of one region tessellated with 64, 48 and 32 segments
    When the outer area is measured
    Then it equals the hand value within 1.5 % and a real 5 mm gap keeps both faces

  @id-kernel-triangles-reference
  @level-quick
  @mode-differential
  Scenario: The sample figure agrees with trimesh region by region
    Given the sample figure at 1:50 and the kernel triangles stored with the owned areas
    When trimesh samples the outer area of each region from the very triangles
    Then the owned areas equal trimesh within the case tolerance

  @id-section-faces-not-inherited
  @level-quick
  @mode-differential
  Scenario: A thermal sectionFaces declaration shrinks the area and a body solid's own sectionFaces is not inherited
    Given the sample figure with sectionFaces on a thermal solid and on a body solid
    When the outer area of the arms is measured
    Then the thermal declaration removes area and the body declaration changes nothing

  @id-hidden-region-full-mesh
  @level-quick
  @mode-differential
  Scenario: A hidden region counts its full mesh area
    Given the sample figure with the legs region hidden
    When the outer area of the legs is measured
    Then it is not less than the visible area

  @id-small-region-coarse-total
  @level-quick
  @mode-differential
  Scenario: A tiny region is out of the 1:500 total
    Given the sample figure with a feet region of 0.01 square metres at 1:500
    When the total deviation is measured
    Then the tiny region is left out of the total on both sides
