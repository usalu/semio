# Group cancellation verification

The group executor can commit an unload before plugin retirement reports a cleanup error. Cancelling a later member used to overwrite that recorded failure with a cancellation result. The regression reproduced this in `20261229T142110190Z-9367-6iom1a`. The executor now reports the first committed member's cleanup failure, preserves the committed count, and stops before starting the next member. A cancelled operation with no earlier cleanup failure still reports cancellation.

The neutral group-step vectors now run through the group executor and reflect its independent-member behavior. All 18 cases and direct regressions passed in `20261229T142256008Z-17977-k6kuzw`. The independent SQLite oracle checked both cancellation vectors in `20261229T142319319Z-19654-vwub64`.

The ShellHost now keeps the metadata of plugins retired before group cancellation. A current cached provider listing of the same URL allows immediate reuse. Unconfirmed metadata waits for discovery, and retiring an entry from an old or removed source does not publish it in the current group. The combined group suites passed 77 tests and 193 assertions in `20261229T142615632Z-33813-zlizjm`. [Metadata retention evidence](group-cancel-audit.md)
