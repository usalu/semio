Feature: Public launcher installers delegate to native bootstrap
  Scenario: A caller supplies an explicit directory
    Given a caller chooses a destination with spaces or non-ASCII characters
    When the Bash or PowerShell launcher entry runs
    Then the native launcher action receives the same directory as one argument

  Scenario: A caller omits the destination
    When either launcher entry runs without a directory
    Then the native launcher action owns the platform default

  Scenario: A machine joins the fleet before full developer setup
    Given the checkout's native bootstrap
    When the worker needs a repository launcher
    Then provision calls the same native launcher action directly
