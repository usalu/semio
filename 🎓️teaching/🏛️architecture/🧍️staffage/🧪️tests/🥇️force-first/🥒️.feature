@capability-staffage-structure
@oracle-numpy-staffage-structure
@comparison-staffage-structure-v1
Feature: Supports that cannot balance a load balance its forces first
  The structural solver projects the load wrench (three forces, three moments) onto what the supports can give. A plain least-squares projection trades newtons against newton-metres, so a body that only tips showed a force residual that depended on the unit of length. `solveForceFirst` gives, of all wrenches the supports can supply, the one with the smallest unbalanced force and among those the one with the smallest unbalanced moment.

  THE REFERENCE is numpy: singular value decompositions of the stiffness matrix give the lexicographic least-squares wrench and the plain projection.

  @id-wall-hung-boiler
  @level-quick
  @mode-differential
  Scenario: A wall-hung boiler whose centre of mass lies beside its rail
    Given a pin on the wall rail and a roller against the wall below it, and a weight 0.07 mm beside the line through both
    When the reactions are solved
    Then no force is left unbalanced and the residual is the moment of the weight about the rail alone
    And the plain projection leaves a force of more than a millinewton

  @id-seeded-supports
  @level-quick
  @mode-differential
  Scenario: Seeded supports of rank one to five
    Given stiffness matrices of one to five independent support rows and a seeded load wrench each
    When the wrench the supports give is computed
    Then every rank below six is covered, the wrench equals the lexicographic least-squares solution numpy computes with its singular value decomposition and never leaves more force than the plain projection

  @id-full-rank
  @level-quick
  @mode-differential
  Scenario: Supports of full rank
    Given a stiffness matrix of six independent support rows
    Then the solution equals the minimum-norm solution and nothing is left unbalanced
