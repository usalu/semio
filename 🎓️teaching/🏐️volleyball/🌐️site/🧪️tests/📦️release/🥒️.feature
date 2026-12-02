Feature: Release staging
  Scenario: Export a verified static site
    Given a release artifact for volleyball.semio-tech.com with complete local references
    When it is staged
    Then its public files are exported without private artifact metadata
  Scenario: Reject an incomplete or wrongly addressed artifact
    Given an existing staged site and an invalid release artifact
    When staging is attempted
    Then the existing staged site remains usable
  Scenario: Reject a remote runtime dependency
    Given a release artifact that loads its module entry or stylesheet from another origin
    When staging is attempted
    Then the external dependency is rejected and the existing export remains usable
