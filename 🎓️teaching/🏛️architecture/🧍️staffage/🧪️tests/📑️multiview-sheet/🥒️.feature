@capability-staffage-multiview-sheet
@oracle-lxml-pymupdf-ezdxf-ezdwg-staffage-multiview
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: The multiview sheet and the view-aware exports
  The plan, the front elevation and the side elevation of one evaluated state share one sheet, one paper scale and one time.
  Every size on paper is metres times 1000 divided by the scale denominator, whichever file format carries it.
  THE REFERENCE is lxml (SVG), PyMuPDF (PDF), ezdxf (DXF) and ezdwg (DWG): the subject writes the files and hands over their bytes, the oracle measures them with its own readers.

  @id-size-pointing-adult
  @level-quick
  @mode-differential
  Scenario: Physical size of a pointing standing adult in line, third and first angle
    Given a standing adult in the pose pointing at the first authored scale in light line
    When the sheet is composed in third-angle and in first-angle projection and written as SVG, PDF and DXF
    Then lxml reads the SVG, PyMuPDF the PDF and ezdxf the DXF, every figure is metres times 1000 divided by the denominator millimetres wide and tall, the DXF holds the extents in metres, the plan shares its x origin with the side elevation and the front its ground line, the arrangement follows the projection and no prose spells the raw representation id

  @id-size-walking-commuter
  @level-quick
  @mode-differential
  Scenario: Physical size of a walking commuter at 0.3 s of the walk cycle, solid
    Given a walking commuter at 0.3 s of the clip walk-cycle at the second scale in dark solid
    When the sheet is composed in third-angle and first-angle projection and written as SVG, PDF and DXF
    Then every size is read back from the files and equals metres times 1000 divided by the denominator

  @id-size-tilted-window
  @level-quick
  @mode-differential
  Scenario: Physical size of a tilted window under the thermal mode
    Given a tilt window in the pose tilted-open under the thermal mode
    When the sheet is composed in third-angle and first-angle projection and written as SVG, PDF and DXF
    Then every size is read back from the files and equals metres times 1000 divided by the denominator

  @id-size-forklift-moments
  @level-quick
  @mode-differential
  Scenario: Physical size of a forklift in the moments mode
    Given a forklift in its default pose in the moments mode
    When the sheet is composed in third-angle and first-angle projection and written as SVG, PDF and DXF
    Then every size is read back from the files and equals metres times 1000 divided by the denominator

  @id-conventional-symbol
  @level-quick
  @mode-differential
  Scenario: A conventional symbol is marked in the metadata and as a visible localized note
    Given the jogger as the conventional symbol runner-direction-mark
    When the sheet is written as SVG in English and German and as PDF
    Then the fidelity is conventional-symbol in the sheet, the SVG attribute, the note in both languages and the PDF subject

  @id-catalog-dimensions
  @level-quick
  @mode-differential
  Scenario: The catalog dimensions reach the paper within max(2 %, 15 mm)
    Given the four cases at the default pose
    When the paper extents of the three views are read from the SVG
    Then every extent equals the catalog dimension within max(2 %, 15 mm)

  @id-projection-symbol
  @level-quick
  @mode-differential
  Scenario: The projection-method symbol follows ISO 5456-2 as the Wikimedia reference symbols
    Given the first-angle and third-angle symbol geometry
    When it is compared with the reference frustum and circles of the Wikimedia symbols
    Then first-angle circles lie left of the frustum, third-angle circles right, the shortest side of the frustum is on the right, and the sheet draws the third-angle symbol with the circles right

  @id-ground-line
  @level-quick
  @mode-differential
  Scenario: The front ground line extends symmetrically and the height dimension has its extension line
    Given a skateboarder at the second scale
    When the ground line, the figure and the height dimension of the front are measured
    Then the ground overhangs the figure by 0.3 m on both sides, the figure spans the front shapes and the height dimension has a bottom extension line

  @id-unavailable-views
  @level-quick
  @mode-differential
  Scenario: Every unavailable view is typed instead of a substituted sheet
    Given a standing adult at 1:5
    When the sheet is resolved
    Then it is refused with SheetUnavailableError naming elevation, front and plan with a scale code each

  @id-rerun-bytes
  @level-quick
  @mode-differential
  Scenario: The same bytes on a rerun
    Given the same state, scale, mode, language and projection
    When the sheet is written twice as SVG, PDF and DXF
    Then every pair of outputs is byte-identical and the DXF reopens without audit error

  @id-language-labels
  @level-quick
  @mode-differential
  Scenario: Labels follow the language
    Given a first-angle sheet
    When it is written in English and in German
    Then German names Projektionsmethode 1, Draufsicht, Vorderansicht and Seitenansicht and no English caption, English names the first-angle projection and the bilingual overall width

  @id-one-state
  @level-quick
  @mode-differential
  Scenario: The sheet composes projections of one state
    Given a pose pointing at 1:50
    When the views are resolved
    Then every view comes from the one evaluated state and the query is the pose

  @id-cli-arguments
  @level-quick
  @mode-differential
  Scenario: The export command requires a viewpoint or a projection
    Given the arguments of the export command
    When they are parsed
    Then a missing viewpoint, a missing projection, a mix of both and a time without a clip are refused with their reason

  @id-export-file-names
  @level-quick
  @mode-differential
  Scenario: Every output names its view
    Given the export command for a pose at 1:100
    When it runs for elevation, front, plan and both sheet projections in SVG and DXF
    Then it writes ten different files, the viewpoint or projection is in each name and the DXF note names the plan

  @id-clip-instant-name
  @level-quick
  @mode-differential
  Scenario: One instant of a clip keeps its time in the name
    Given the clip walk-cycle at 0.3 s
    When the front is exported as SVG
    Then one file is written whose name holds the instant and whose SVG states the viewpoint

  @id-analysis-dxf-layers
  @level-quick
  @mode-differential
  Scenario: The command line DXF has the layers and entities of the browser export
    Given the forklift in the forces and the moments mode
    When the elevation is exported by the command line and by the browser path
    Then ezdxf reads the same layers and the same number of polylines and the analysis layer

  @id-dwg-encoder-handoff
  @level-quick
  @mode-differential
  Scenario: The DWG encoder receives the viewpoint in the content
    Given a fake encoder that copies its input
    When the front is exported as DWG twice
    Then the content names the viewpoint in the note and both runs are identical

  @id-dwg-sheets
  @level-quick
  @mode-differential
  Scenario: Every sheet is a genuine DWG that reads as the DXF scene
    Given every case in both projections
    When the wasm writer writes each sheet as DWG
    Then ezdwg reads the same layers, polylines and texts that ezdxf reads from the DXF of the same model

  @id-dwg-sheet-export
  @level-quick
  @mode-differential
  Scenario: The sheet-dwg export is one DWG of the evaluated sheet
    Given a standing adult in third-angle projection at 1:100
    When the command line exports sheet-dwg
    Then one DWG named for the sheet is written and ezdwg reads the note and the drawing of the DXF

  @id-mp4-name
  @level-quick
  @mode-differential
  Scenario: An MP4 names its viewpoint
    Given the export command for the plan as MP4
    When ffmpeg is called through a recording port
    Then the name ends with the view, the viewpoint and the scale and the container comment holds the note

  @id-clip-and-zip
  @level-quick
  @mode-differential
  Scenario: A browser clip and a PNG ZIP are named by view and byte-deterministic
    Given a clip of three frames and a PNG sequence
    When each is written twice
    Then the MP4 is an ISO base media file, the ZIP reads back with its manifest naming the viewpoint, the frame names and no corrupt member

  @id-model-space-extents
  @level-quick
  @mode-differential
  Scenario: The model space of each viewpoint is drawn at metres in its own coordinates
    Given the standing adult relaxed at 1:100
    When the DXF of each viewpoint is read
    Then the elevation height equals the front height, the front depth the plan depth and the elevation width the plan width
