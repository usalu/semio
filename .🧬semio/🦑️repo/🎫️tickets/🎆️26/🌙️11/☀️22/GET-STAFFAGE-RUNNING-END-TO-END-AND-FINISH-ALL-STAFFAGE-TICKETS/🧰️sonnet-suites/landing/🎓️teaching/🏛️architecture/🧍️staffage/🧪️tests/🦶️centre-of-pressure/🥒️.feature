@capability-staffage-structure
@oracle-anastruct-staffage-centre-of-pressure
@comparison-staffage-structure-v1
Feature: Centre of pressure of a footprint contact
  A single foot with a 0.25 m by 0.1 m footprint carries a leg of 8 kg and a torso of 62 kg whose offset beside the anchor is a scenario. The contact transmits the moment N·e and the centre of pressure lies under the centre of mass up to half the footprint, then it is clamped at the toe and the foot tips.

  THE REFERENCE is anastruct: a fixed-support beam with the two weights gives the normal force and the base moment of the loaded stance; the centre of pressure is the moment over the normal force clamped at half the footprint.

  @id-within-footprint
  @level-quick
  @mode-differential
  Scenario: Centre of mass within half the footprint
    Given a single foot with a 0.25 m footprint carrying a body whose centre of mass is 0.035 m beside the anchor
    When the structure is solved quasi-statically
    Then the contact transmits a moment N·e, the centre of pressure lies under the centre of mass, the pressure is the normal force over the footprint and the residual is zero

  @id-beyond-footprint
  @level-quick
  @mode-differential
  Scenario: Centre of mass beyond half the footprint
    Given the centre of mass 0.177 m beside the anchor
    When the structure is solved
    Then the centre of pressure is clamped at the toe (0.125 m), the moment residual is the normal force times the overhang and the notes say the foot tips

  @id-assumption-notes
  @level-quick
  @mode-differential
  Scenario: The centre-of-pressure assumption is stated in both languages
    Given the stance within the footprint
    When the notes of the solution are read
    Then they state the centre of pressure assumption in English and German
