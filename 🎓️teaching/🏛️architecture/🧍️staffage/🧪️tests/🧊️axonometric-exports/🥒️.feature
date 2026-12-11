@capability-staffage-axonometric-exports
@oracle-pdfjs-sharp-staffage-axonometric-exports
@comparison-ordered-json-v1
Feature: The axonometric view is exported as SVG, PDF, DXF and DWG like the planar views
  The axonometric view of the sample figure and three authored catalog assets (a human, a vehicle, a component) is written as SVG, PDF, DXF and DWG and by the export command.

  THE REFERENCES are independent readers of the written files: fast-xml-parser (well-formed XML), sharp/librsvg (an independent SVG rasteriser compared pixel by pixel with the vector fills), pdfjs-dist (page count and size of the PDF), ezdxf (the audit the planar DXF export passes), a group-code reader for the DXF polylines and ezdwg for the DWG. The subject states what the writers promise, the oracle reads the files back.
  Tolerances: raster agreement 96 % of the sampled pixels, PDF page size 0.05 mm, DXF and DWG polylines exact.

  @id-svg-raster
  @level-quick
  @mode-differential
  Scenario Outline: The SVG is well-formed and an independent rasteriser agrees with the vector fills
    Given the axonometric light-solid view of <subject> at 1:50
    When the SVG is parsed by fast-xml-parser and rasterised by sharp
    Then it states the viewpoint, the isometric camera and its axis scales
    And at least 96 % of the sampled pixels are painted where the vector fills are

    Examples:
      | id              | subject           |
      | sample-figure   | the sample figure |
      | elderly-with-cane | elderly-with-cane |
      | delivery-van    | delivery-van      |
      | duct-fan        | duct-fan          |

  @id-pdf-page
  @level-quick
  @mode-differential
  Scenario: The PDF is one page of the paper size
    Given the dark-line axonometric view of each subject
    When pdfjs reads the document
    Then it has one page of the scene's width and height and draws operators

  @id-dxf-polylines
  @level-quick
  @mode-differential
  Scenario: The DXF holds every visible polyline on its layer and passes the ezdxf audit
    Given the CAD scene of each subject
    When the group codes are read and ezdxf audits the sample figure and the vehicle
    Then every polyline is there, with no error and no fix, and the header note is kept

  @id-export-command
  @level-quick
  @mode-differential
  Scenario: The command writes the view under a name that carries the viewpoint
    Given --viewpoint axonometric with and without --camera
    When svg, pdf and dxf are exported
    Then the files exist, their names carry axonometric and the camera, and progress is reported

  @id-dwg-readback
  @level-quick
  @mode-differential
  Scenario: The DWG holds every visible polyline on its layer and ezdwg reads it back
    Given the CAD scene of each subject and the export command with --format dwg
    When the wasm writer encodes it and ezdwg reads the file
    Then AC1024 in metres, the layers with their colours and lineweights and every polyline and the note are the scene's, the file name carries the viewpoint, progress is reported and a cancelled export is rejected
