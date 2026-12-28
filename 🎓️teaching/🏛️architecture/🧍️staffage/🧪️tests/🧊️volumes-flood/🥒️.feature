@capability-staffage-volumes-flood
@oracle-trimesh-scipy-staffage-volumes-flood
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: The outer area of a thermal region is the surface the air from outside reaches
  `volumes-thermal-coverage` counts a face of a region's solids as outer surface (C29, C31) when the air flooded from outside through the thermal solids of the scale reaches it, or when a solid of another region
  that the air reaches covers it. The faces of a cavity that the solids close off (the bore of a capped tube, the inside of a casing of panels, a hollow knob) do not count; an open tube end, a cup or a slot of at least
  half a smallest feature lets the air in, a gap of at most a quarter feature does not. A solid enclosed in a cavity covers nothing. The flood reports its cell (`info:floodCellM`), which is a quarter feature unless the
  asset is so large that the budget of the grid raises it, and it stops when the operation is cancelled.

  THE REFERENCES are the hand-computed areas of the fixture (tubes, caps and casings) and an independent flood: trimesh voxelisation with the connected components of scipy (`🐍️.py`), fed with the very triangles of the kernel that the subject hands over as raw bytes.

  @id-closed-cavities
  @level-quick
  @mode-differential
  Scenario: Closed cavities do not count, open ones do
    Given a tube capped at both ends, at one end and at none, a casing of six panels, the same casing with a slot of 20 mm and with a slit of 1 mm
    When the outer area of their region is measured
    Then it equals the hand value: the bore and the inside of the casing count only where the air gets in

  @id-other-region-covers
  @level-quick
  @mode-differential
  Scenario: Another region covers but does not hide
    Given a tube closed by caps of another region, a block on a slab of another region and a casing around a core of another region
    When the outer area of each region is measured
    Then faces covered by a solid the air reaches count, faces that look at an enclosed solid or into the closed cavity do not

  @id-passes-through-shell
  @level-quick
  @mode-differential
  Scenario: A part that passes through a closed shell covers nothing inside it
    Given a casing of six panels and a bar of another region that comes from outside through one panel and ends 2 mm above the floor
    When the outer area of the casing is measured
    Then it is the outside of the casing alone: beyond the bar lies the closed cavity, so neither the floor under it nor the inside of the panel counts

  @id-glazed-cavities
  @level-quick
  @mode-differential
  Scenario: The contents of a closed glazed cavity count their whole surface
    Given the glazed box, a casing of six panels with a glass lid, with a core, an absorber plate lying or floating in it, a header through its floor and a spigot reaching into it
    When the outer area and the area seen from outside through the glazing are measured
    Then they equal the hand value (E3): the contents of the cavity count their whole surface, what is mostly outside counts only what the air reaches, and with the glass opaque nothing is seen

  @id-independent-flood
  @level-quick
  @mode-differential
  Scenario: The flood equals an independent implementation
    Given the triangles of every case
    When trimesh and scipy flood a voxel grid of the same cell
    Then the areas agree within the tolerance of the fixture

  @id-hollow-arm
  @level-quick
  @mode-differential
  Scenario: The rule measures a capped hollow arm like a solid one
    Given the sample figure at 1:50 with its left arm as a tube closed by two discs
    When the thermal coverage is measured
    Then the outer area of the arms equals that with a solid rod, grows by the bore when one disc is removed, the cell is reported and an aborted run throws

  @id-flood-budget
  @level-quick
  @mode-differential
  Scenario: The flood keeps a quarter feature as cell, half a feature as cover, and its budget and cancellation work
    Given the casing of six panels flooded with a grid budget of 2000 fine blocks and with a throwing tick
    Then the cell is a quarter and the cover half of the smallest feature, the budget raises the cell and still closes the cavity, and a throwing tick stops the flood

  @id-narrow-lid
  @level-quick
  @mode-differential
  Scenario: A narrow lid opening at a coarse print scale
    Given a box with 6 mm walls and a 14 mm open slit in its lid
    Then the inside of its floor exchanges heat with outside air at 1:500
    And shutting the slit encloses the same floor

  @id-air-passage
  @level-quick
  @mode-differential
  Scenario: A declared air passage the flood cannot resolve
    Given the sample figure with `thermal.minimumAirPassageM` of 0.12 mm and of 3 mm
    When the thermal coverage is measured
    Then the cell of 1 mm keeps a third of the 3 mm passage and the 0.12 mm passage, whose cell the budget of the flood raises, is a finding

  @id-open-in-another-pose
  @level-quick
  @mode-differential
  Scenario: A region that one pose shows is not a closed cavity
    Given an insert that lies in a closed casing in the default pose and hangs outside it in a second pose
    When the thermal coverage is checked without and with that pose
    Then the closed cavity is reported only without it, and trimesh and scipy find the insert shown in that pose alone
