@capability-staffage-dwg-format
@oracle-ezdwg-staffage-dwg
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: The DWG writer owns its format code and agrees with independent implementations
  The dependency-free Rust writer owns its checksums, compression, bit codes and JSON reader; each is judged by an independent implementation.

  THE REFERENCE for the container is ezdwg, a DWG reader that shares no code with the writer: the subject writes the DWG through its wasm module and hands the bytes over as raw output, ezdwg reads them and what it finds is compared with the scene. The checksums, the compression and the bit and JSON codecs of the crate are judged by acadrust and serde_json in the cargo tests of the crate (`🧪️cargo/🖊️dwg-format.rs`).

  @id-bit-codes
  @level-quick
  @mode-differential
  Scenario: Bit codes are read back by an independent decoder
    Given a pseudo-random sequence of B, BB, BS, BL, BD, DD, RC, RS, RL, RD, H, CMC and OT values
    When they are written and read with acadrust's bit reader
    Then every value equals the written one
    And the polyline coordinates written through the wasm module are read back by ezdwg to the same values

  @id-json-text
  @level-quick
  @mode-differential
  Scenario: The JSON reader equals serde_json
    Given documents with escapes, surrogate pairs, exponents, nesting and invalid input
    When they are parsed by this crate and by serde_json
    Then accepted documents yield equal values and rejected ones are rejected by both
    And the texts of a scene with escapes and surrogate pairs are read back by ezdwg unchanged

  @id-container-model
  @level-quick
  @mode-differential
  Scenario: The container of the model scene is valid for a second independent reader
    Given the model scene fixture
    When ezdwg-core opens the file
    Then it reports AC1024, the header variables (metre units, extents), one object record per written handle, and every record parses with a valid size

  @id-container-sheet
  @level-quick
  @mode-differential
  Scenario: The container of the sheet scene is valid for a second independent reader
    Given the sheet fixture
    When ezdwg-core opens the file
    Then it reports AC1024, the header variables, one object record per written handle, and every record parses with a valid size

  @id-container-empty
  @level-quick
  @mode-differential
  Scenario: The container of an empty scene is valid for a second independent reader
    Given a scene without layers
    When ezdwg-core opens the file
    Then it reports AC1024, the header variables of an empty drawing, one object record per written handle, and every record parses with a valid size

  @id-container-large
  @level-quick
  @mode-differential
  Scenario: The container of a scene of 4 000 polylines spans several pages
    Given a scene of 4 000 polylines
    When ezdwg-core opens the file
    Then it is larger than three pages and reports AC1024, one object record per written handle, and every record parses with a valid size
