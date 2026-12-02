# Worksheet Output Capacity

The worksheet address output requests separate allocations for its path, node path, namespace, local name, and revision, copies them under the work budget, and transfers the completed fields without allocation. Retained-capacity quotes and one-buffer cancellation releases support owner accounting.

A focused standalone Rust harness passed three tests covering Unicode, one-byte work grants, capacity quotes, releases, and the final address. The full managed build was not run because of the reported low memory headroom.

## Funded worksheet output stage

The new ticket-local output stage separates one semantic work unit from the physical bytes needed for one UTF-8 scalar or a worksheet node index. Capacity is quoted before a write, and a short copy grant or zero fuel preserves every output field and its capacity. Each funded turn writes one scalar, one index, or advances one field. The revision is emitted one hexadecimal digit at a time. The index must fit the cross-language safe integer range. The existing final address handoff can move the finished fields without copying their contents.

The focused test reproduces repeated starvation in the current production output at one fuel unit. It then completes three neutral addresses with the staged output at one fuel unit, including a Unicode part path and both SpreadsheetML namespaces. The exact final values match the existing large-grant path. Python independently computes UTF-8 byte totals, and the Rust test verifies each denied and funded turn, unchanged capacity during writes, and unsafe index refusal. The harness compiles the live worksheet output module with lightweight identity and snapshot types. There were no production edits to the watched guest sources.

The stage still needs wiring into the Store-bound lookup, including exact source binding, funded authority-header handoff, and actual allocator receipts. Output capacity is first requested per complete field using the current reserve path. Before this can replace the existing wrapper, fund a separately authorized allocation and integrate the exact returned capacity. Worksheet identity's minimum dispatch grant and depth-dependent revision traversal remain independent blockers for a complete one-unit lookup.

The Office retry passed the descriptor prerequisite into guest compilation. A live sample showed 104 compiled units, 349 cache reuses and two units compiling on fleet workers. Chromium still awaits publication. The sealed Hub retry is waiting for capacity and the earlier-source Base mounted test remains in Cargo execution.

## Funded lookup route and address handoff

The staged worksheet lookup now distinguishes an output copy request from work, capacity and release requests. A missing copy grant returns the quoted byte count without changing the address output. A funded turn returns the actual bytes copied alongside its work. The guarded prefix routes both values to existing charge handling and skips charging when a probe moved nothing. It reuses the captured Store-read check before advancing the prefix.

Completing output now requests a separate address-authority transfer. Until that turn is funded, the worksheet cursor owns every output field and its original weak binding. A successful transfer leaves scratch storage for the existing retirement phase. A second transfer or a foreign snapshot is refused. The preview handoff remains separate after scratch storage releases.

Two isolated output and route tests passed, including repeated foreign-owner refusal and byte-accurate funding for a Unicode path and the worksheet index. Four preview and authority tests passed, including insufficient transfer grants and preservation of the original owner. The staged source also parsed against current worksheet and prefix definitions. The tests use lightweight lookup identity and Store stand-ins. They do not measure actual authority-header moves or allocation effects in the real mounted framework. The combined implementation remains ticket-local during Office guest compilation.

The host prerequisite recovered, all 723 guest units were admitted, and fleet compilation is active. The immutable Hub retry entered graph planning. The older-source mounted Store smoke remains in Cargo execution.
