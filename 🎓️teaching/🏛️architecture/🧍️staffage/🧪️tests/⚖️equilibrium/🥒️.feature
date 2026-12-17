@capability-staffage-equilibrium
@oracle-numpy-staffage-equilibrium
@comparison-ordered-json-v1
Feature: Equilibrium of seeded random rigid trees
  A language-agnostic specification; the seeded trees and the numpy oracle live in 🧫️fixtures/⚖️equilibrium/🔣️.json.

  THE REFERENCE is numpy: determinate supports by its equilibrium equations, indeterminate pins by an independent assembly of the equal-stiffness spring model, computed live from the seeded trees by python. The owned solver states a verdict per tree, the oracle states the same verdict from its own reactions and resultants.

  @id-support-families
  @level-quick
  @mode-differential
  Scenario: The trees cover every support family
    Given the seeded rigid trees of 4 to 9 bones with random masses and point loads
    When the support families are collected
    Then there are at least 18 trees and the families are fixed, pin-roller and three-pins

  @id-residual
  @level-quick
  @mode-differential
  Scenario: The residual of every tree vanishes
    Given every tree solved quasi-statically
    When the sum of all forces and moments about the origin is formed
    Then it is below 1e-9 relative

  @id-oracle-reactions
  @level-quick
  @mode-differential
  Scenario: The reactions equal the numpy solution
    Given every tree with supports of the family fixed, pin-roller or three-pins
    When the reactions are compared with the numpy equilibrium solution, or the numpy equal-stiffness spring solution for three pins
    Then they agree within 1e-9 relative

  @id-joint-balance
  @level-quick
  @mode-differential
  Scenario: Every bone balances against its children at the joints
    Given every tree solved quasi-statically
    When the joint loads of each bone are formed
    Then they balance the weights, loads and reactions of the bone and its children

  @id-root-cut
  @level-quick
  @mode-differential
  Scenario: The root cut carries no resultant
    Given every tree solved quasi-statically
    When the cut at the start of the root member is read
    Then axial force, shear and moment vanish relative to the loads

  @id-member-stations
  @level-quick
  @mode-differential
  Scenario: Every member reports at least 24 stations
    Given every tree solved quasi-statically
    When the stations of every member are counted
    Then each member has at least 24
