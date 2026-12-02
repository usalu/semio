# Mounted XLSX cancellation dispatch

The editor already has a registered public action for cancellation. The action accepts the exact operation ID and generation as fixed-width lowercase hexadecimal strings and verifies the actor and instance at dispatch. The browser builds the same arguments in the registered progress control. The staged [driver](xlsx-mounted-cancel-dispatch.rs) uses the real mount, action dispatch, fixture maintenance, result acknowledgement, snapshot and history from the new scalar test. It counts distinct charged lookup receipts and uses their original identity for cancellation. A host turn by itself does not count as a lookup.

The worker still has to publish a correlated lookup receipt from a paid worksheet lookup against the Store-captured read. The driver deliberately cannot infer that receipt from aggregate UI progress or from construction inputs. The staged test compares the snapshot and package within the same process, checks that the operation drains and receives no late outputs, then sends a scalar write on the existing public action and checks that Calamine reads it at the exact requested coordinate. The separate package oracle can check all sheets and the raw array declaration once the mounted test runs.

Validation checks Rust syntax and current production call shapes only. The driver remains ticket-local while Office watches live editor code. It has not been type-checked with the workspace or run as a mounted test.

The isolated Rust test passed against the production decoder extracted from its source. It round-tripped the largest unsigned ID and a generation above the exact JavaScript number range, and rejected short and uppercase wire values. It used a minimal stand-in for the value enum.
