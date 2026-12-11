@capability-staffage-view-synchrony
@oracle-mathjs-staffage-view-synchrony
@comparison-ordered-json-v1
Feature: View synchrony
  Every view is a restyling of the same evaluated state.

  THE REFERENCE is mathjs: it recomputes the model-space coordinates of every shape (origin and scale of the scene metadata), the deviation between views and languages and the overlap of label boxes with its own matrix arithmetic and comparison functions; the subject judges the same scenes with plain arithmetic and asserts every bound.

  @id-identical-geometry
  @level-quick
  @mode-differential
  Scenario: Every shape has the same model-space coordinates in every view
    Given the reference walker carrying a bag in a pose, drawn at 1:100 and 1:50 in the elevation, front and plan viewpoints
    When it is drawn in dark-line, dark-solid, light-line, light-solid, thermal, forces and moments
    Then every shape id present in a view has the same model-space coordinates in every other view and no view draws a shape the light-solid view lacks

  @id-language-independent-geometry
  @level-quick
  @mode-differential
  Scenario: The geometry is language independent
    Given the same state drawn in English and in German at 1:500 and 1:50 in the elevation, front and plan viewpoints
    When the shapes of each view are compared
    Then every shape id has the same model-space coordinates in both languages whatever the width of the labels

  @id-labels
  @level-quick
  @mode-differential
  Scenario: Labels neither overlap nor print raw floating point numbers
    Given the forces view with labels on in the elevation, front and plan viewpoints
    When the labels of the forces, moments and thermal views are measured
    Then label texts do not overlap one another and no label prints a raw floating point number

  @id-label-budget
  @level-quick
  @mode-differential
  Scenario: A complex rig keeps its labels within the budget of the scale
    Given the English oak in the windy pose at every authored scale
    When the labels of the forces and moments views are counted
    Then there are at most as many as the label budget of the scale or the reactions require, and none of their boxes overlap

  @id-foliage-neutral
  @level-quick
  @mode-differential
  Scenario: Foliage regions are drawn neutral in the forces and moments views
    Given the English oak at 1:100 in the windy pose
    When its filled foliage shapes are looked up in the forces and moments views
    Then each is filled with the light tone colour of its shape

  @id-distributed-load
  @level-quick
  @mode-differential
  Scenario: A distributed load is labelled once, with its resultant
    Given the English oak at 1:50 in the windy pose
    When the texts of the forces view are read
    Then at most two texts name a distributed load and no text prints a numbered load
