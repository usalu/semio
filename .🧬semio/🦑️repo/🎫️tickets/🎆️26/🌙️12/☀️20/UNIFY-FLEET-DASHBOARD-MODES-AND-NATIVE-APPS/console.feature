Feature: Fleet console dashboard
  Scenario: Inspect fleet telemetry
    Given a console with an authenticated agent and its inventory
    When I view the fleet
    Then CPU and memory are displayed as percentages
    And the machine appears in the topology
    When I select that machine
    Then its accounts, programs, processes, and blockers are displayed

  Scenario: Inspect an inventory snapshot
    Given that the fleet has stored history
    When I select a historical timestamp
    Then that timestamp is sent to the state endpoint
    And live controls are unavailable until I return to live

  Scenario: Submit explicit machine controls
    Given an authenticated live machine
    When I choose a CLI and submit a prompt
    Then the action targets the selected machine with that CLI and prompt
    When I confirm a listed process termination
    Then the action targets the same machine and the listed PID

  Scenario: Switch language
    Given an authenticated console in English
    When I select Deutsch
    Then the navigation, labels, and status are presented in German

  Scenario: Inspect and control a development server
    Given the selected machine advertises a development project
    When I start that project
    Then the action targets the selected machine and project
    And the development page is exposed as an HTTP or HTTPS link
    When I confirm stopping the development server
    Then the action names the server's PID
    When I confirm cache cleanup
    Then the action targets the selected machine

  Scenario: Recover from expired access
    Given the console has authenticated successfully
    When a refresh rejects the access token
    Then the console displays the connection form again
