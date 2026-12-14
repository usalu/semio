@capability-staffage-dxf-export
@oracle-ezdxf-staffage-dxf
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: DXF export reopens in an independent reader
  The staffage DXF writer produces an R2000 (AC1015) document in metres: header note, layers with ACI colour and snapped lineweight, closed or open LWPOLYLINEs and escaped TEXT.

  THE REFERENCE is ezdxf: the subject writes the DXF and hands the bytes over as its raw output, ezdxf reads and audits the file, and what it finds is compared with what the subject states from the model scene.

  @id-header-note
  @level-quick
  @mode-differential
  Scenario: The header note records asset, instant, representation, viewpoint, scale and fidelity
    Given the model scene of a 1.80 m figure with four layers and the note "staffage walking-commuter walk-cycle t=0.3 dark-line plan 1:100 conventional-symbol"
    When it is written as DXF AC1015
    Then ezdxf reads the note as the project name

  @id-version-units-audit
  @level-quick
  @mode-differential
  Scenario: A model scene written as DXF R2000 is read and audited by ezdxf
    Given the model scene of a 1.80 m figure with four layers
    When it is written as DXF AC1015
    Then ezdxf reads version AC1015, $INSUNITS 6 and $MEASUREMENT 1
    And ezdxf.audit() reports zero errors and zero fixes
    And the layouts are Model and Layout1

  @id-extents-layers-polylines-text
  @level-quick
  @mode-differential
  Scenario: Extents, layers, polylines and text stay exact
    Given the model scene of a 1.80 m figure with four layers
    When it is written as DXF AC1015
    Then the header extents equal the model bounds to 1e-6 and equal ezdxf's bounding box of the polylines
    And every layer keeps its ACI colour and snapped lineweight, every polyline its closed flag and coordinates, and the text its escapes

  @id-turned-texts
  @level-quick
  @mode-differential
  Scenario: Turned texts keep their rotation
    Given a layer with one text without rotation, one turned by 90 degrees and one turned by -30 degrees
    When it is written as DXF AC1015
    Then ezdxf reads every text with its content, height, insertion point and rotation in degrees

  @id-empty-scene-and-refusals
  @level-quick
  @mode-differential
  Scenario: An empty scene audits clean, lineweights snap and non-metre scenes are refused
    Given a scene without layers and the lineweights 48 and 0
    When it is written as DXF AC1015
    Then ezdxf.audit() reports no error, 48 snaps to the valid lineweight 50 and 0 stays 0
    And a scene in millimetres is refused because DXF $INSUNITS 6 is metres
