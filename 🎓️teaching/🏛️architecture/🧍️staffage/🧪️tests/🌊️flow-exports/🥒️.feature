@capability-staffage-flow-exports
@oracle-ezdxf-staffage-flow-exports
@comparison-ordered-json-v1
Feature: Every 2D export carries the thermodynamic air flow
  The thermal view shows the air flow by default everywhere, so a thermal export carries all its layers unless it is told not to. Every file is written by the export command line of a boiling kettle in cool, moist, slowly moving air and reopened by a third-party reader: svgelements and the XML parser of Python, numpy, PDFium and pikepdf, ezdxf, ezdwg, PyAV and ffmpeg.

  THE REFERENCE is ezdxf, which resolves the AutoCAD colour indices of the flow layers and holds their table of the fixture; the subject runs every check of the former test on the written files and states that they hold together with the facts it can name (refusals, marks, layer table, frame times, frame counts).

  @id-command-line
  @level-quick
  @mode-differential
  Scenario: The command line draws the flow by default and refuses its flags by name where they make no sense
    When a thermal export names no --flow
    Then it draws all flow layers, and --flow none draws none
    And the environment flags lie over the resolved environment and the flow flags become its conditions and mark detail
    And --flow, the environment flags and the flow flags are refused by name outside the thermal view, without a flow or for a 3D model format

  @id-svg-and-pdf
  @level-quick
  @mode-differential
  Scenario: The SVG holds the flow in its analysis layer and the PDF shows warm air above the warm body
    When the thermal view is exported as SVG and as PDF and reopened by svgelements and PDFium
    Then stream lines, arrow heads, tracers, vapour, fog and parcel paths are in the layer group of the analysis field, inside the projected flow domain, in the colours of the flow paint
    And the export with --flow none has no flow mark and the same figure
    And the page shows warm-coloured pixels above the kettle that the page without flow does not show

  @id-frames-of-a-pose
  @level-quick
  @mode-differential
  Scenario: The frames of a pose advance the flow and nothing else
    When the pose plays its flow for one second at two frames per second
    Then the legends state the field 14.00, 14.50 and 15.00 s after the start
    And everything but the flow marks and the flow legends is the same in every frame
    And every tracer has moved downstream by the frame time, measured as travel time along its stream

  @id-looping-clip
  @level-quick
  @mode-differential
  Scenario: The frame after the last of a loop is its first
    When a looping clip is exported at its start, at its middle and one duration after its start
    Then the flow marks one duration later are the marks of the start
    And the marks of the middle are others

  @id-dxf-and-dwg
  @level-quick
  @mode-differential
  Scenario: DXF and DWG carry the flow as model-space geometry on named layers
    When the thermal view is exported as DXF and reopened by ezdxf
    Then the flow layers have their colours and lineweights and the drawing audits clean
    And the stream polylines are the projected stream points in metres
    And vapour and fog are circles inside the flow domain
    And the DWG read by ezdwg has the same layers and polylines

  @id-multiview-sheets
  @level-quick
  @mode-differential
  Scenario: The sheets draw one field at one instant in every cell
    When the multiview sheet is exported as SVG and as DXF
    Then every cell has the tracers of the same field, each at the same paper x in elevation and plan and the same paper y in elevation and front, unless the body hides it from one side
    And the flow legends stand once
    And the CAD sheet has the flow layers of every view

  @id-frame-sequences-and-videos
  @level-quick
  @mode-differential
  Scenario: Frame sequences and videos play the flow of a pose
    When the pose is exported as PNG sequence and MP4
    Then the files hold the scheduled frames at the frame rate and the frames differ
