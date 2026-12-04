# Native Tool Execution Authority

The direct lightweight tool route, registered native probes, inherited tool preparation and native provider and pin lookup now use the same bounded registry read and authority check. The exact authored bytes keep their existing fast path. For changed bytes the existing registry validator checks the complete live declaration, including duplicate keys. Rust replaces only each validated tool summary with its compiled value, compares the full result with the ordered authored registry, and supplies the compiled registry to execution. This keeps command order, executable locators, caller rules, admission, environment, tool policy and pin references bound to the existing executable.

## Verification

- The old Rust preparation admitted the authored registry and falsely refused both compact JSON and a valid localized summary. The corrected production preparation passed all 14 cases from the shared JSON fixture. Its three accepted variants ran a real Node child and exactly matched an independent direct process on arguments, cwd, environment sanitization, output and exit status 19. The eleven denied variants stopped before child launch, covering invalid summaries, executable locators, allowed callers, capacity, invocation arguments, environment, pins, locator and tool order, and duplicate top-level and nested summary keys.
- The focused Rust test executable passed all 13 inventory, authority, pin, version and state-routing tests. The separate public inventory gate passed all 32 cases after sharing the bounded reader. Inventory still reports valid live summaries and refuses malformed or missing declarations.
- The focused native command executable runs the actual production command preparation and starts the prepared child. It excludes the separate managed workspace, run record and fallback dispatch layers. A new complete installed release has yet to exercise this change.

## Repeat

```sh
repo --lang=en tools exec --light python -- "$T/build-live-tool-inventory.py" \
  --exec /absolute/path/to/pinned/rustc "$G/optimized/release/deps"
repo --lang=en tools exec --light python -- "$T/verify-tool-execution-authority.py" \
  "$G/live-tool-execution/repo" --node /absolute/path/to/node \
  --runtime-cache /absolute/path/to/verified/runtime/cache
```

The builder accepts `--exec --unit` to compile the maintained Rust tests from the same cached dependencies. The host Python fallback was used where the installed release could not route Python. The Node and runtime executable were resolved from the existing registered host installations.
