Feature: Linked component staging copy
  Scenario: Copy-on-write or portable copy preserves the component
    Given the component bytes in the linked-copy fixture
    When the component is copied to a new staging path with best-effort cloning
    Then the staged bytes equal the source and remain unchanged when the source changes
  Scenario: An existing staged path is not replaced
    Given an existing staged file with the fixture's existing bytes
    When the component copy attempts exclusive creation
    Then it fails with EEXIST and preserves the existing bytes
