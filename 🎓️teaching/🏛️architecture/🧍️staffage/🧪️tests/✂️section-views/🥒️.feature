@capability-staffage-section-views
@oracle-shapely-staffage-section-views
@comparison-ordered-json-v1
Feature: Sectioned side, front and plan views are named as sections and marked in the side view and the plan
  A representation may declare that its side elevation, front or plan view is a section: `sections.elevation.plane` is the lateral position of a vertical cut plane along the forward axis in metres (seen from the right), `sections.front.plane` the forward position of a vertical cut plane across it, `sections.plan.plane` the height of a horizontal one,
  each with a bilingual label such as A-A. Captions then read "Section A-A" / "Schnitt A-A" instead of "Front elevation" / "Vorderansicht", the side elevation at 1:100 and 1:50 shows the cut-line marker of a front or plan section at the plane, the plan the marker of an elevation section
  (thin chain line with thick ends, viewing arrows and letters), and the cast index records the section. A plane outside the asset is a validation issue in English and German.

  THE REFERENCE is shapely: it builds the cut line, cuts the thick ends and moves the end points along the viewing direction; python reads the authored sections of the catalog assets with its own code. The hand-computed numbers of the fixture agree with it.

  @id-marker-vectors
  @level-quick
  @mode-differential
  Scenario: The marker equals the hand-computed vectors
    Given the markers of a 1.4 m by 3.3 m object at 1:100 and 1:50
    When shapely places them
    Then every line, thick end and arrow tip equals the hand-computed millimetres

  @id-side-view-marker
  @level-quick
  @mode-differential
  Scenario: The side view draws the marker at the plane
    Given the curtain wall bay with sections A-A and B-B
    When its side view is depicted at 1:100 and 1:50
    Then the marker items equal the shapely placement for the evaluated extent and carry the letters

  @id-plan-marker
  @level-quick
  @mode-differential
  Scenario: The plan draws the marker of an elevation section
    Given the cooking pot with the elevation section A-A at the lateral plane 0
    When its plan is depicted at 1:100 and 1:50
    Then the marker items equal the shapely placement and the arrows point to the far side

  @id-marker-absent
  @level-quick
  @mode-differential
  Scenario: No marker at 1:200, textless, in the front and plan views or without sections
    Given the curtain wall bay at 1:200, textless, in the front view and in the plan, and the solar thermal collector
    When the scenes are depicted
    Then no marker item is drawn

  @id-captions
  @level-quick
  @mode-differential
  Scenario: Captions name the section
    Given a front view declared as section A-A and one without a section
    When the captions are read in English and German
    Then they read "Section A-A", "Schnitt A-A", "Front elevation", "Vorderansicht", "Plan section B-B" and "Grundriss-Schnitt B-B"

  @id-caption-titles
  @level-quick
  @mode-differential
  Scenario: Scenes of a sectioned asset are titled as sections
    Given the front and plan scenes of the curtain wall bay and the front scene of the solar thermal collector
    When the texts are read
    Then they contain "Section A-A", "Plan section B-B" and "Front elevation"

  @id-section-catalog
  @level-quick
  @mode-differential
  Scenario: The catalog declares its sections at every authored scale
    Given the sectioned catalog assets
    When their authored representations are read
    Then every authored scale declares exactly the sections of the fixture at the planes of the fixture

  @id-elevation-section-catalog
  @level-quick
  @mode-differential
  Scenario: The catalog declares its elevation sections at the stated scales only
    Given the catalog assets with an elevation section
    When their authored representations are read
    Then the elevation plane is the fixture plane at the stated scales, absent at every other, and no front section is declared

  @id-plane-outside
  @level-quick
  @mode-differential
  Scenario: A plane outside the asset is rejected
    Given the sliding door with a plan section at 9 m and the cooking pot with an elevation section at 9 m
    When the assets are validated
    Then the issue section-plane-outside is reported in English and German

  @id-label-language
  @level-quick
  @mode-differential
  Scenario: A section label that differs between the languages is rejected
    Given the sliding door with a plan section labelled "Longitudinal door section" in English and "Türlängsschnitt" in German
    When the asset is validated and its side elevation is drawn in both languages
    Then the issue section-label-language is reported in English and German, because the label stands beside the cut line and the two sheets place the same shapes differently, while the label "B-B" in both languages is accepted and both sheets place the shapes alike

  @id-declared-sections
  @level-quick
  @mode-differential
  Scenario: The declared labels and planes are accepted
    Given the sectioned catalog assets
    When they are validated
    Then there is no section-label-language and no section-plane-outside issue

  @id-cast-index
  @level-quick
  @mode-differential
  Scenario: The cast index records the section
    Given a cast of the sliding door plan and one of its side elevation
    When they are exported
    Then the index of the plan carries the plane and the label of the section, the side index none, and the index file the plane
