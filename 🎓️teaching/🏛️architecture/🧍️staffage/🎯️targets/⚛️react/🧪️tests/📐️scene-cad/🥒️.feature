Feature: Planar playground CAD export
  Scenario: A moving placement is exported at the playhead in model metres
    Given a figure follows a route with a rotated and mirrored plan projection
    When the planar scene is composed and written as DXF and DWG
    Then its coordinates match the live placement at the playhead in metres
    And both drawings retain the figure geometry
    And cancellation stops the export
