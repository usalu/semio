# Browser library retry feedback

When the browser library cannot confirm a store, the replacement gate re-presents its prompt after a failed retry. The library branch previously discarded the gate's failure reason. The shared close dialog now accepts an optional already-localized failure message, announces it as an alert, and preserves its existing typed store failure handling and file-backup requirement for discard. The generic supersede dialog uses the same localized failure text.

The language-neutral fixture and mounted React Testing Library DOM test at `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🧪️tests/🧩️component` exercise the real library target and gate in English and German, including retry failure, cancellation, and the backup requirement. A third case checks the generic supersede branch's too-large failure and cancellation.

The focused DOM suite passed all 3 tests in run `20261229T200729254Z-98859-9jl8o5` using:

```sh
repo tools exec --light vitest -- run --config '🧰️framework/🛍️products/💻️os/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts' '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🧪️tests/🧩️component/🟦️.tsx'
```

The regression could not be run red before implementation: `repo test-file` rejected both its initial location and the prior generic dialog suite as unowned. The test was moved into the existing renderer DOM suite convention. A subsequent `repo test-file` snapshot request was cancelled after waiting for capacity; the lightweight run above used the declared suite config directly. No pre-change regression run or full typecheck is claimed.

## Cancellable library retry

The library-only prompt remains mounted with the shared saving state while retrying. Cancel aborts the request and dismisses the prompt; a late store confirmation cannot authorize replacement. The bounded confirmation wait observes the existing signal, while the store operation itself remains owned by its existing port. Generic file-picker prompting is unchanged.

The mounted renderer suite was run red first (two new localized progress cases failed), then passed 5 tests in run 20261229T201048413Z-12682-09a1z6. The existing generic and library gate suites passed 13 tests in run 20261229T201108720Z-14219-aidlzj with the adjacent ticket-local Vitest config. The normal OS unit config excludes these older suites. No full typecheck was run.

The coordinator added an already-cancelled retry case. It first failed because the storage port ran once (`20261229T201239657Z-20390-gylwkv`). The target now checks the signal before entering that port. The final focused regressions passed 5 mounted component cases (`20261229T201254606Z-21367-xogj5h`) and 23 gate, owner and mount tests with 52 assertions (`20261229T201254606Z-21368-3vgslu`). The browser quota acceptance now expects saving progress and exercises cancelling one retry before a separate failed retry. The full browser case still awaits the assembled candidate; the updated release suite discovered all 18 cases (`20261229T201254606Z-21366-gt2u2j`).

The mounted keyboard test first demonstrated that focus had moved to the document body when Retry disappeared, for both locales (`20261229T201731344Z-40089-wldp54`). The shared guard now moves focus to Cancel when saving begins. All five mounted cases passed after the change (`20261229T201743588Z-40933-ce8met`), including Escape from that focused control. The assembled-site quota case now asserts the same focus and keyboard cancellation.
