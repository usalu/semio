# Funded projection adapter audit

In b2f7943f418d, 19 cursor diagnostics are missing-method errors for FieldProjectionSource work quotation and funded view/key operations. Live and captured files are byte-identical: DSL trait owner 05af9813b053fe2aae64291c84581291a2c992f6641ee551244efd2a08f7decf; Pack source-turn cc6b00e5a83d86c5718b2e7715ae8742d885e5c294bb2f187b644c7e5bd70f35; BorrowedPackSource 9127159b0e7f8d7895ca7afa24134d7a26db9c075acece0f019174d5d1fe4661; PrefixSource c6bc7ff1daea7c7385cbd833deabf0fd73a0dfb6b5e1cf160382def059ddb7c1.

The cursor obtains a source quotation before funded access and rejects a funded view that spends more than quoted, or returns no result after doing work. Existing funded cursor tests cover short and exact grants and settlement. A constant default quotation is not sound for arbitrary source callbacks or nested ranked map/set traversal. Source quotation must not scan unpaid data; the existing native receiving source explicitly requires this.

BorrowedPackSource currently forwards only raw view/key and loses identity, source-specific quotes and funded views, and paged keys. PrefixSource preserves identity and transforms ordinal paths, but loses the other operations and paged keys. A separate prepared adapter owns already-paid views and must not charge the original a second time. These adapter changes are held until the trait owner establishes sound bounded accounting for all affected sources.

The ticket structural regression and independent SQLite path oracle run 20261228T154112341Z-16749-wkxrdi is red for the missing adapter operations, with the path oracle passing. It does not substitute for Rust runtime custody and cancellation tests. No compiler or production adapter source was changed in this audit.

## Adapter forwarding follow-up

BorrowedPackSource and PrefixSource now delegate original identity, paged-key access, source quotations and funded views directly, preserving the original effect. PrefixSource composes the retained ordinal prefix for every path operation. The structural/SQLite regression passes 3 tests and 44 assertions (20261228T154847843Z-31161-7urop1). The existing Rust funded cursor suite now contains an exact/one-short view and key witness using its own EffectBank, and the existing PrefixSource suite checks forwarded identity, quotes and paths. These Rust witnesses have not been compiled or run.

OriginalCauseLoan and ExtensionInvocationCause do not transparently wrap one source. Their domain ordinal depends on dynamic outer diagnostic metadata and some branches delegate to separate job and retirement projections. Sound no-unpaid-read quotation needs source-bound outer selection and a real bounded contract for every branch. Those owners remain unchanged and unsupported under the trait’s fail-closed default pending that contract.
