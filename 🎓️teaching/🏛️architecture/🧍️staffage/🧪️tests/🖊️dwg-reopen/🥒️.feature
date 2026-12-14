@capability-staffage-dwg-export
@oracle-ezdwg-staffage-dwg
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: DWG export reopens in an independent reader
  The dependency-free Rust writer encodes a ModelScene as a genuine AC1024 drawing, reached through its wasm module (built on demand by `repo ./📜️script.ts wasm`).

  THE REFERENCE is ezdwg, a DWG reader that shares no code with the writer: the subject writes the DWG and hands the bytes over as its raw output, ezdwg reads the file and what it finds is compared with what the subject states from the model scene. The Rust side of the same files is read back by acadrust and ezdwg-core in the cargo tests of the crate (`📦️packages/🦀️rust/🧪️cargo`).

  @id-wasm-module
  @level-quick
  @mode-differential
  Scenario: The wasm module is built by its own target
    Given staffage_dwg.wasm is missing or older than a source of the Rust crate
    When a test asks for the DWG module
    Then repo ./📜️script.ts wasm builds it for wasm32-unknown-unknown and a failing build fails the test
    And the module is available through wasm and its output is read by ezdwg as AC1024

  @id-model-scene
  @level-quick
  @mode-differential
  Scenario: A model scene written as AC1024 is read back by ezdwg
    Given the model scene of a 1.80 m figure with four layers, two polylines on the body layer and one text
    When it is written through the wasm module
    Then the file starts with the signature AC1024
    And ezdwg reads metres and insertion units 6
    And every layer keeps its ACI colour and lineweight
    And the LWPOLYLINE count, closed flags and coordinates equal the scene to 1e-9 and the TEXT keeps its string, position and height

  @id-turned-texts
  @level-quick
  @mode-differential
  Scenario: Turned texts keep their rotation in the DWG
    Given a layer with one text without rotation, one turned by 90 degrees and one by -30 degrees
    When it is written through the wasm module
    Then ezdwg reads every text with its string, position, height and rotation in degrees
    And the DXF of the same scene has as many turned texts as the scene, and a rotation that is not a finite number is refused

  @id-house-turned-texts
  @level-quick
  @mode-differential
  Scenario: The vertical dimensions of a real house stay turned
    Given the second floor plan of the street court house at 1:50, whose vertical dimension texts are turned by 90 degrees
    When it is written as DWG and as DXF
    Then ezdwg reads every entity of the scene and the number of turned texts in the DWG and in the DXF equals the number in the scene

  @id-sheet-scene
  @level-quick
  @mode-differential
  Scenario: The multiview sheet states its view and is byte deterministic
    Given the sheet model scene with PLAN- and FRONT- layers and a note layer
    When it is written twice
    Then both files are equal and ezdwg finds the three layers and the note

  @id-empty-scene
  @level-quick
  @mode-differential
  Scenario: An empty scene is read back completely
    Given an empty scene
    When it is written
    Then ezdwg reads the version, the units and no entity

  @id-large-scene
  @level-quick
  @mode-differential
  Scenario: A scene of 2000 polylines of 12 points is read back completely
    Given 2000 polylines of 12 points
    When it is written
    Then the file is larger than two pages and ezdwg reads every polyline

  @id-refused-scenes
  @level-quick
  @mode-conformance
  Scenario: A scene in millimetres and a polyline of one point are refused with the reason
    Given a scene in millimetres and a polyline of one point
    When they are written
    Then the first is refused because the units must be "m" and the second because a polyline needs at least two points

  @id-progress-cancellation
  @level-quick
  @mode-conformance
  Scenario: Progress and cancellation flow through the writer
    Given a job control with a progress callback and an abort signal
    When the signal is aborted before or during the encoding
    Then the write rejects, and an uncancelled write reports 0 of 1 and 1 of 1 in English and German
    And a configured CLI runner is reached

  @id-missing-module
  @level-quick
  @mode-conformance
  Scenario: A missing module is named in both languages
    Given a wasm location that does not exist
    When the DWG is written
    Then a DwgUnavailableError names staffage_dwg.wasm and says how to build it in English and in German
