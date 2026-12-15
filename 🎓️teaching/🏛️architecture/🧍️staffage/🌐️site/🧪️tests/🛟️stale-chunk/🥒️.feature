@capability-staffage-stale-chunk-recovery
@oracle-playwright-vite-staffage-stale-chunk
@comparison-ordered-json-v1
Feature: Staffage can recover when a cached document references code removed by a release
  A document cached before a release names scripts the new release no longer serves. The bootstrap of the document replaces the current history entry once with a recovery path the static host answers through the archive's 404 document, and the archive restores the original address when it starts.

  THE REFERENCE is a real browser: Chromium, driven by Playwright, loads the same production bootstrap in front of a tiny application built by Vite. A missing hashed entry raises the browser's own `error` event on the script, and a missing lazy chunk makes the helper of Vite's build dispatch its own `vite:preloadError`. The fixed clock, the recovery record and the throwing storage are set in the browser before the document runs, and the address, history and storage the browser ends with must equal what the bootstrap does in the owned run.

  @id-first-missing
  @level-quick
  @mode-differential
  Scenario Outline: The first missing module after a release
    Given the document was opened on a URL with a query and a fragment
    When the <module> fails to load
    Then Staffage replaces the current history entry with a fresh recovery path that the static host serves through the archive's 404 document
    And the original query and fragment remain intact

    Examples:
      | id           | module       |
      | entry-script | entry script |
      | lazy-chunk   | lazy chunk   |

  @id-restore
  @level-quick
  @mode-differential
  Scenario: The replacement document starts the archive
    Given the current URL uses a recovery path issued by this tab
    When the archive starts
    Then Staffage restores the original pathname without loading a document or adding a history entry

  @id-unrelated-404
  @level-quick
  @mode-differential
  Scenario: An unrelated 404 page starts the archive
    Given this tab has already attempted to recover another URL
    When the archive starts on an unrelated 404 path
    Then Staffage keeps the current address

  @id-cooldown
  @level-quick
  @mode-differential
  Scenario: A module fails again during the cooldown
    Given a recovery navigation began less than a minute ago
    When another entry or lazy module fails
    Then the page does not navigate again
    And the failure remains available to the page

  @id-storage
  @level-quick
  @mode-differential
  Scenario: Storage is unavailable
    Given session storage throws
    When an entry or lazy module fails
    Then the page does not navigate
    And the failure remains available to the page

  @id-unrelated-asset
  @level-quick
  @mode-differential
  Scenario: An unrelated asset fails
    When an image fails to load
    Then the page does not navigate
