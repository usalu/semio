@capability-staffage-rigid-trees-3d
@oracle-numpy-staffage-rigid-trees-3d
@comparison-ordered-json-v1
Feature: Seeded three-dimensional rigid trees
  Eight seeded trees with lateral offsets, sagittal angles, abduction, twist, uniform masses and loads with three force components and three couples. The numpy oracle composes the
  frames as matrix products and solves the root reaction, the joint loads and the member cuts in a right-handed frame with explicit conversion (`🧫️fixtures/🏗️rigid-trees-3d/🔣️.json` is written by `🐍️.py`).

  THE REFERENCE is numpy. It builds the eight trees from the same seeds, composes every bone frame, sums the wrench of every subtree and of every distal part and answers every statement
  below for every tree. The subject answers the same statements with the owned solver and the stored oracle values, with the tolerances of the original checks; the verdict of a scenario is one boolean per tree.

  @id-tree-coverage
  @level-quick
  @mode-differential
  Scenario: The trees cover lateral offsets, spread and twist
    Given the eight seeded trees
    When the bones of every tree are read
    Then there are at least eight trees and each has a bone with a lateral offset above 0.01 m, an abduction above 5 degrees and a twist above 5 degrees

  @id-bone-frames
  @level-quick
  @mode-differential
  Scenario: Every bone frame equals the oracle frame
    Given a seeded tree with a fixed support at the root
    When the bone frames are composed
    Then the origin and the three axes of every bone equal the matrix product of the oracle within 1e-9

  @id-root-reaction
  @level-quick
  @mode-differential
  Scenario: The root reaction has six components and the residuals vanish
    Given a seeded tree with a fixed support at the root
    When the structure is solved
    Then the reaction equals the oracle in all six components and all six residual components vanish relative to the load

  @id-joint-loads
  @level-quick
  @mode-differential
  Scenario: Every joint transmits the oracle force and moment vector, torsion and both bendings
    Given a seeded tree with a fixed support at the root
    When the structure is solved
    Then the force and moment vector, the axial force, both shears, the torsion and both bending moments of every joint equal the oracle

  @id-member-cuts
  @level-quick
  @mode-differential
  Scenario: Every member is cut with the oracle axial force, both shears, torsion and both bending moments
    Given a seeded tree with a fixed support at the root
    When every member is cut at its root and at mid-length
    Then the axial force, both shears, the torsion and both bending moments equal the oracle
