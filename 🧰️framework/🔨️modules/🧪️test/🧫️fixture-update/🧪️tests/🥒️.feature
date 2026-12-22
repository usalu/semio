Feature: Fixture update mode
  A normal test run never writes a tracked fixture; only the one switch SEMIO_FIXTURES_UPDATE=1 does.

  Scenario: A normal run refuses a changed fixture with a diff
    Given a committed fixture "present.json" holding "old"
    When a test holds the output "new" against it without the switch
    Then the test fails naming the path, both sizes, both short hashes and the first differing line
    And "present.json" still holds "old"

  Scenario: A normal run refuses a missing fixture and creates nothing
    Given no fixture "nested/missing.json"
    When a test holds an output against it without the switch
    Then the test fails with the kind "missing"
    And the folder "nested" does not exist

  Scenario: The update mode writes only what differs
    Given a committed fixture "present.json" holding "old"
    When a test holds the output "new" against it with SEMIO_FIXTURES_UPDATE=1
    Then the outcome is "written" and the fixture holds "new"
    And holding "new" again is "same"

  Scenario Outline: Only the enabled value switches the mode
    Given the environment <environment>
    Then the mode is <mode>
    Examples:
      | environment                | mode   |
      | none                       | normal |
      | SEMIO_FIXTURES_UPDATE=1    | update |
      | SEMIO_FIXTURES_UPDATE=true | normal |
      | SEMIO_UPDATE_GOLDEN=1      | normal |

  Scenario: The guard fails on a test that writes beside itself or declares a private switch
    Given the corpus of test sources in "🔣️.json"
    Then the guard reports exactly the expected findings in TypeScript, Rust and the Python oracle
    And no test source of the checkout has a finding
