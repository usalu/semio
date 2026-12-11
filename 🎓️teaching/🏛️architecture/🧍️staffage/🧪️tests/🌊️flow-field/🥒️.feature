@capability-staffage-flow-field
@oracle-numpy-scipy-staffage-flow-field
@comparison-ordered-json-v1
Feature: Thermodynamic flow field
  The flow view shows a velocity, temperature and vapour field reconstructed from the parcels of jets and plumes, the streams traced through it and the tracers advected along them.

  THE REFERENCE is numpy and scipy, computed live by python from the fixture: the documented field re-implemented with numpy, the continuous entrainment line sink and the flux through a disc integrated by scipy `quad`, streams and tracers integrated by scipy `solve_ivp` (DOP853). The owned side states the verdict of every old check against the stored reference values; the python side states the verdict of the live computation.

  @id-field-matches-numpy
  @level-quick
  @mode-differential
  Scenario: The field matches its independent re-implementation
    Given the parcels of the plume, the jet and the twin from their classical similarity solutions in still air
    When the field is sampled inside, beside, above and far from the stream and on the ground
    Then velocity, induced speed, temperature excess and vapour excess match the numpy field at every sample point

  @id-overlapping-streams-mix
  @level-quick
  @mode-differential
  Scenario: Overlapping streams mix
    Given two equal jets through one outlet
    When the field is sampled on their common axis, beside it and at their edge
    Then the temperature and vapour excess on the axis are those of one jet, the velocity is twice that of one jet everywhere, and only at the edge, where ambient air is left in the mixture, the excesses of the two add

  @id-line-sink
  @level-quick
  @mode-differential
  Scenario: A plume draws ambient air in
    Given the top-hat plume of Morton, Taylor and Turner
    When the radial inflow is read beside the plume
    Then it matches the continuous line sink of strength 2 pi b alpha w with its ground image, integrated by scipy quad, within 3 percent

  @id-volume-flux
  @level-quick
  @mode-differential
  Scenario: The Gaussian profile carries the plume's volume flux
    Given the top-hat plume of Morton, Taylor and Turner
    When the vertical velocity is integrated over a horizontal plane
    Then the flux matches pi b squared w of the similarity solution plus the flux the entrainment line sink drives through the same disc (scipy quad) within 3 percent

  @id-impermeable-ground
  @level-quick
  @mode-differential
  Scenario: The ground is impermeable
    Given a plume, a jet and a twin above the ground plane
    When the field is sampled on the ground
    Then its vertical velocity is zero

  @id-streams-and-tracers
  @level-quick
  @mode-differential
  Scenario: Streams and tracers follow the field
    Given the field of the plume, the jet and the twin
    When a stream is traced from a seed and a tracer rides along it
    Then its points match scipy solve_ivp in arc length, its travel time the integral of the slowness, and the tracer the particle scipy advects in time
