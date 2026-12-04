# Media Command Routing

The command bar sends shell-owned media and snapshot exports through the existing input funnel, preserving their addressed owner and arguments. The funnel checks that an addressed media command is a shell command declared by the active app before invoking the existing guarded document transfer. The PDF descriptor declares the export as a shell command, and command resolution preserves its definition and app owner.

The neutral route/search fixture passed three tests (27 assertions). The actual input funnel Vitest passed all 13 tests, including wrong-owner rejection. A direct run of the separately registered example-offers fragment did not register its tests; its source assertion was updated for the expanded condition. No browser or Cargo run was started.
