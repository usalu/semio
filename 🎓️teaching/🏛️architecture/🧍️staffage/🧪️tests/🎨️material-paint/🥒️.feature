@capability-staffage-material-paint
@oracle-shapely-staffage-material-paint
@comparison-ordered-json-v1
Feature: The solid views paint the colour of the material
  A material may name its display `colour` and `opacity`. The light and dark solid views paint them (the dark theme mixes the colour until it is legible on the dark paper); the display option `paint` is `material` by default and `tone` keeps the grey ramp. A cut element is mixed toward the ink of the theme so that the cut reads first, what lies beyond a cut is mixed toward the paper, and an elevation keeps the depth its author modelled in the tones. Shapes and faces of one coloured surface show no line between each other. An asset without colours is painted as before.

  THE REFERENCE is numpy for the colour mixes and shapely for the outlines of joined surfaces (🐍️.py).

  @id-palette
  @level-quick
  @mode-differential
  Scenario: Colours are themed, cut, pushed beyond and deepened
    Given the colours and tones of the fixture
    When they are mixed for both themes
    Then the mixes equal those of the oracle

  @id-surfaces
  @level-quick
  @mode-differential
  Scenario: Shapes of one surface show no line between each other
    Given abutting and overlapping boxes of the fixture as elevations
    When they are drawn as light line and light solid views
    Then the outlines are as long as the outline of the union of each surface

  @id-fills
  @level-quick
  @mode-differential
  Scenario: A section paints the cut darkest and what lies beyond paler
    Given a section with a cut wall, cut ground, a wall beyond and a pane
    When it is drawn light and dark, painted by material and by tone
    Then the fills equal those of the oracle

  @id-width-tone
  @level-quick
  @mode-differential
  Scenario: The outline of a filled shape passes evenly from its own colour into ink as the shape grows wider
    Given boxes of one material from two to eleven pen widths of mean width
    When they are drawn as light and dark solid views
    Then up to four pens the outline is the tinted line, from six pens on it is ink and between them it is their mix by width

  @id-axonometric-seam
  @level-quick
  @mode-differential
  Scenario: Coplanar faces of one material are one face in the axonometric view
    Given two abutting boxes of the fixture
    When they are drawn isometrically with one material and with two
    Then one material draws the edges of one box and two materials add the seam

  @id-validation
  @level-quick
  @mode-differential
  Scenario: An opacity needs a colour and every house material has one
    Given the materials of the fixture
    When their display colours are judged
    Then the codes equal those of the oracle
