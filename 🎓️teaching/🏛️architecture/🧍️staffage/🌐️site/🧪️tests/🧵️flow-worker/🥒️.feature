@capability-staffage-flow-worker
@oracle-vite-staffage-flow-worker
@comparison-ordered-json-v1
Feature: The air flow worker is browser code
  The air flow worker is bundled apart from the page, with the worker plugins of the site alone. It reaches the library through its barrel, so the Node cast exporter must be replaced there too, or the release build stops at the first Node built-in.

  THE REFERENCE is Vite itself, run over the same worker plugins: Rollup lists the modules a bundle holds, and Vite warns of every Node built-in module it replaces with an empty stand-in for the browser, naming module and importer. The checks of the site must equal what Vite and Rollup report.

  @id-worker-plugins
  @level-quick
  @mode-differential
  Scenario: Worker plugins
    Given the site's build configuration
    Then the worker bundle replaces the Node cast exporter with the same browser stand-in as the page bundle

  @id-worker-bundle
  @level-long
  @mode-differential
  Scenario: Worker bundle
    When the air flow worker is bundled with the worker plugins of the site
    Then the bundle is produced and reaches no Node built-in module
