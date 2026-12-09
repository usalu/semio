@capability-repo-launcher-provision-contract
@no-oracle-launcher-runtime-provisioning
@comparison-ordered-json-v1
Feature: A pinned runtime is fetched once and verified
  The launcher provisions its pinned runtime from a synthetic archive that a loopback server
  serves, so the pin, the download, the integrity check, the extraction, the version probe and
  the atomic publication are exercised end to end without the network. Every vector comes from
  shared://📥️provision-contract/🔣️.json which states the expected outcome of each archive mutation,
  the retry schedule of a refused rename and the refusals of a hostile source or host.

  @id-integrity-refuses-each-mutation
  @level-quick
  @mode-conformance
  Scenario: A flipped, truncated, oversized, memberless, mismatching or missing archive installs nothing
    Given a synthetic runtime archive on a loopback server and the vectors shared://📥️provision-contract/🔣️.json
    When the launcher provisions the runtime from each mutated archive
    Then the honest archive installs into the cache and every mutation is refused for its own reason
    And a refused mutation leaves nothing behind but the lock file

  @id-concurrent-starts-download-once
  @level-quick
  @mode-property
  Scenario: Several launchers that start at once on an empty cache download once
    Given a synthetic runtime archive on a loopback server
    When four launchers start at once on an empty cache
    Then exactly one download happens and every launcher gets the same executable
    And a second start finds the install without the network

  @id-tools-partition-wins
  @level-quick
  @mode-conformance
  Scenario: The tools partition is preferred over the user cache and receipts are trusted only when they match
    Given a runtime installed in the tools partition
    When the launcher locates and provisions the runtime
    Then the tools partition answers and nothing is downloaded
    And a runtime at the extraction ceiling is present while one byte above it is not
    And a receipt of another archive is not trusted

  @id-cancelled-download-leaves-nothing
  @level-quick
  @mode-error
  Scenario: A cancelled download stops promptly and leaves no staging directory
    Given a server that stalls after ten bytes
    When the caller cancels while the archive is arriving
    Then the launcher answers cancelled within five seconds and installs nothing
    And no staging directory and no published install remain

  @id-transient-rename-is-repeated
  @level-fundamental
  @mode-conformance
  Scenario: A rename a scanner refuses for a moment is repeated after 10 to 1280 ms, 2.55 s in all
    Given a publication rename that the host refuses as transient
    When provisioning publishes the runtime with the retry schedule of shared://📥️provision-contract/🔣️.json
    Then it waits 10, 20, 40 up to 1280 ms between eight repetitions and reports the last transient error
    And any other error ends the waiting at once
    And a missing file or no error is never transient

  @id-hostile-sources-are-refused
  @level-quick
  @mode-error
  Scenario: A plain-http mirror, a too long cache path and an unsupported host are refused
    Given a request whose mirror, cache path or host is unacceptable
    When the launcher provisions the runtime
    Then it refuses with the text identifier of the vectors before downloading anything
