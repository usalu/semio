@capability-staffage-representation
@oracle-d3-staffage-representation
@comparison-ordered-json-v1
Feature: A requested scale resolves to an authored, derived or unavailable representation
  A preset scale (500, 200, 100, 50) takes exactly the representation the asset authored for it, or its explicit unavailable decision with reason, limiting
  feature, supported scales and alternatives. A custom scale inside the valid range of an authored representation resolves to it as a derived use that names the
  source representation and its range; outside every range it is unavailable. Nothing is substituted or enlarged silently, paper size always follows the requested
  scale (1.80 m = 3.6 / 9 / 18 / 36 mm), and viewport zoom magnifies the finished drawing without changing which geometry is drawn.

  THE REFERENCE is the raw sample figure document read without the owned resolver (the decision table of the representations, the valid ranges, the symbols) and d3-scale, whose linear map takes the metre to paper millimetres and the finished drawing to the screen. The print profile gap is restated from the raw profile document.

  @id-exact-preset
  @level-quick
  @mode-differential
  Scenario: A preset scale resolves to exactly its authored drawing
    Given a figure with authored drawings for 1:200, 1:100 and 1:50
    When 1:200, 1:100 and 1:50 are requested
    Then the authored drawing of that scale resolves, marked exact, and it is the very representation of the asset

  @id-derived-scale
  @level-quick
  @mode-differential
  Scenario: A custom scale inside a valid range resolves as a derived use
    Given the valid range 75…150 of the 1:100 drawing
    When 1:120 is requested
    Then the 1:100 drawing resolves as derived with requested 120 and its valid range, and the scene and the evaluated state name the same source

  @id-paper-size
  @level-quick
  @mode-differential
  Scenario: Paper size follows the requested scale and never the source drawing
    Given the figure at 1:200, 1:120, 1:100, 1:60 and 1:50
    When the scene is drawn
    Then one model metre is 1000 / d paper millimetres, the paper height is the figure height times that factor and the 1:100 scene is taller than the 1:200 scene

  @id-unavailable-scale
  @level-quick
  @mode-differential
  Scenario: A scale without a drawing is declared unavailable and never drawn
    Given 1:500 declared unavailable and 1:1000 outside every valid range
    When either is requested
    Then the resolution is unavailable, lists the supported scales 200, 100, 50, offers alternatives, states a reason in both languages and drawing it throws

  @id-resolution-labels
  @level-quick
  @mode-differential
  Scenario: Derived and unavailable resolutions are labelled in both languages
    Given the resolutions of 1:120, 1:100 and 1:500
    When their labels are written in English and in German
    Then the labels name the requested scale, the source scale, the valid range and the supported scales

  @id-unsuitable-drawing
  @level-quick
  @mode-differential
  Scenario: A drawing that violates the print profile is unsuitable and refused
    Given a figure whose 1:500 drawing holds two shapes 0.13 m apart and the default print profile
    When 1:500 and 1:200 are requested
    Then 1:500 is unsuitable with a gap violation, the supported scales and an alternative scale, drawing it throws and 1:200 resolves as authored

  @id-symbol-resolution
  @level-quick
  @mode-differential
  Scenario: Symbols are resolved separately from scales
    Given the position dot of the figure
    When the symbol is requested at 1:500 and an unknown symbol is requested
    Then the known symbol resolves as a symbol and the unknown one is refused by name

  @id-zoom-keeps-geometry
  @level-quick
  @mode-differential
  Scenario: Viewport zoom does not select geometry
    Given the figure at 1:100
    When it is shown at zoom 0.5, 1, 2 and 4
    Then the drawn shapes and the paper scene are identical and only the screen size scales with the zoom
