Feature: Repository image custody
  Scenario: Ordinary collection sees an idle-looking leased repository image
    Given a canonical image or namespace has an active shared Native lease
    And the mount has no open files
    When ordinary image collection runs under disk pressure
    Then the image and its receipt remain
  Scenario: Ordinary collection sees an unrelated idle image
    Given an unrelated image has no open files
    When ordinary image collection runs under disk pressure
    Then the unrelated image is removed
  Scenario: Ordinary repair sees a repository image without a receipt
    Given a repository image or namespace has an incomplete receipt
    When ordinary repair runs
    Then the repository image remains
