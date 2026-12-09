@capability-repo-launcher-runtime-outside-partition
@no-oracle-launcher-runtime-outside-partition
@comparison-ordered-json-v1
Feature: On Windows the runtime never runs from the tools partition
  A running Windows image pins the directory it lives in and the tools partition is attached and
  detached by renaming it, so the launcher resolves the user cache first on Windows, copies a
  runtime that only the tools partition holds into the user cache and runs the copy. Every other
  platform keeps the tools partition first. The scenarios drive the real provisioning of a
  synthetic installed runtime for the platform named win32 on every host.

  @id-user-cache-wins-on-windows
  @level-fundamental
  @mode-conformance
  Scenario: The user cache wins on Windows and the tools partition on every other platform
    Given a runtime installed in the tools partition and in the user cache
    When the launcher locates it for win32 and for linux
    Then Windows resolves the user cache while every other platform resolves the tools partition

  @id-tools-copy-is-adopted-once
  @level-quick
  @mode-conformance
  Scenario: A runtime that only the tools partition holds is copied into the user cache once
    Given a runtime installed only in the tools partition and a server that must not be asked
    When the launcher provisions it for win32 twice
    Then the first start copies it into the user cache with no download and the copy runs
    And the copy is byte-equal, stays executable and a second start reuses it unchanged

  @id-adoption-is-race-free
  @level-quick
  @mode-property
  Scenario: Peers that adopt at the same moment end with one valid copy
    Given a runtime installed only in the tools partition
    When sixteen launchers adopt it at the same time
    Then every one of them runs the user cache copy and none is refused
    And no staging directory is left and nothing is downloaded

  @id-refused-adoption-keeps-the-tools-copy
  @level-quick
  @mode-error
  Scenario: A refused adoption never fails the start
    Given a runtime installed only in the tools partition and a cache location that cannot be created
    When the launcher provisions it for win32
    Then the tools partition copy still runs

  @id-running-image-pins-its-directory
  @level-long
  @mode-conformance
  Scenario: On a Windows host a running image blocks renaming its directory and the adopted copy does not
    Given a runtime image that runs from the tools partition
    When the tools partition is renamed while the image runs and again while the adopted copy runs
    Then the first rename is refused and the second succeeds
    And a host that is not Windows answers that it could not exercise the pin
