@capability-staffage-legend-units
@oracle-ajv-staffage-legend-units
@comparison-ordered-json-v1
Feature: Legends state units and conventions
  Every analytic scene (thermal, forces, moments) carries legends with a unit, a sign convention and an interpretation in English and German; plain views carry none. THE REFERENCE is ajv, an independent JSON Schema validator that judges the legends and texts of the scenes the owned depiction draws.

  @id-legend-fields
  @level-quick
  @mode-differential
  Scenario: Analytic views carry complete legends
    Given the reference walker carrying a bag, drawn at 1:50 in the thermal, forces and moments views
    When ajv judges the legends of each scene
    Then each scene has legends with a unit, a title, a convention and an interpretation in English and German, at least two colour stops between 0 and 1, a maximum not below the minimum and a legend layer

  @id-plain-views
  @level-quick
  @mode-differential
  Scenario: Plain views have no legends
    Given the scenes of every view that is not thermal, forces or moments
    When ajv judges their legends
    Then there are none

  @id-conditions-assumptions
  @level-quick
  @mode-differential
  Scenario: Conditions and assumptions are lines of their own
    Given the thermal scene in English
    When ajv matches the texts of its legend layer
    Then a line starts with Conditions: when a legend has conditions and a line starts with Assumption: when a legend has assumptions, and at least one of them exists

  @id-legend-language
  @level-quick
  @mode-differential
  Scenario: The legend text follows the requested language
    Given the forces scene in German
    When ajv matches the texts of its legend layer
    Then a text names the Normalkraft

  @id-dark-paper
  @level-quick
  @mode-differential
  Scenario: Analytic views can be drawn on dark paper
    Given the analytic scenes in the dark theme
    When ajv judges background and first text colour
    Then the background is #001117 and the ink is #f7f3e3

  @id-tick-spacing
  @level-quick
  @mode-differential
  Scenario: Legend ticks are at least 6 mm apart
    Given the tick labels of the forces legend grouped by legend
    When ajv judges the distances of neighbouring labels
    Then there is at least one group and every distance is at least 6 mm
