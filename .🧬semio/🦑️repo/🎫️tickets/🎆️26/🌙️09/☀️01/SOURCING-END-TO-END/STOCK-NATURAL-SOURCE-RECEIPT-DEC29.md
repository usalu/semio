# Stock file transport receipt boundary

Stock import can use the existing mounted natural-file action and 64 KiB signed guest page lane once its native action declaration and retained input receiver exist. The browser runtime already drives prepare, begin, page receipts, complete and cancellation while preserving its instance lane and loan. The Stock action and paid receiver remain unmounted; no UI was exposed.

An actual flaw in this shared transport allowed a foreign accepted-completion receipt arriving during cancellation to resolve an action as completed before checking its owner, sequence, command kind, extent or loan. It also accepted a completion before the completion command had ever been offered. The cancellation branch now requires a previously offered completion and the exact owner, sequence, kind, extent, operation, generation, instance and terminal index before treating completion as having won. A valid completion that raced cancellation still wins and delivers its real notice.

The neutral cases cover exact, each changed field, missing loan and completion before offer. The real stream test produced seven false completions before the identity fix and one before-offer false completion before the temporal fix; all cases now pass, with lodash equality as an independent identity oracle. Twenty-one focused transport tests passed; five 100–200 MB stress cases were deliberately not run while the native queue owns capacity. No native compiler or browser was run.

The next concrete boundary is the native declaration plus real retained paged input loan for Stock and its resumable UTF-8/parser consumer, followed by ordered mutation admission and durable receipt. This change does not establish those missing boundaries or a complete CSV action.
