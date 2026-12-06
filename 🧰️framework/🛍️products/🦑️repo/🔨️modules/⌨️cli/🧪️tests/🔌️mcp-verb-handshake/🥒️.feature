@capability-repo.cli.mcp-verb
@no-oracle-repo-cli-owned-mcp-verb-wiring
@comparison-ordered-json-v1
Feature: The in-process repository MCP server answers a recorded conversation
  The subject serves the shared conversation through the in-process repository server. It checks
  the declared repository vocabulary and unknown initialize members. The compiled-executable
  contract is covered separately by 🧪️tests/🚪️public-process/🟦️.ts.

  shared://🔌️mcp-verb-handshake/🤝️handshake.json states the conversation and vocabulary.

  @id-the-verb-completes-the-handshake
  @level-fundamental
  @mode-conformance
  Scenario: The repository server answers initialize, tools/list and resources/list
    Given the conversation shared://🔌️mcp-verb-handshake/🤝️handshake.json
    When the host serves the conversation through the in-process repository server
    Then the initialize result carries the stated protocol version, server name, server version and capabilities, and the declared tool and resource names equal the stated ones

  @id-initialize-ignores-unknown-members
  @level-fundamental
  @mode-conformance
  Scenario: An initialize request carrying an unknown member is still accepted
    Given the conversation shared://🔌️mcp-verb-handshake/🤝️handshake.json
    When the host serves the conversation through the in-process repository server
    Then the initialize response is a result rather than an error

  @id-the-dry-run-starts-no-server
  @level-quick
  @mode-conformance
  Scenario: The in-process `--dry-run` entry point returns successfully
    Given the conversation shared://🔌️mcp-verb-handshake/🤝️handshake.json
    When the host invokes the entry point with `mcp --dry-run`
    Then it returns successfully
