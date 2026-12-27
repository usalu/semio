# Renderer isolation and natural bind receipt

The natural-file bind dispatch now forwards the captured effect owner through the existing input funnel and requires an applied outcome. Refused or superseded inputs reach the existing kept-file warning. The neutral receipt fixture failed on the missing module before implementation, then passed all three cases (Bun run `20261226T182136268Z-76965-307wvl`). AJV independently validated the fixture's outcome mapping (run `20261226T182217055Z-79303-8quj7u`).

The shared playground Vite configuration selects one real renderer boot adapter. Both adapters retain their former options and disposal behavior. Real Vite transforms of the shared entry and selected adapter passed for both backends while the resolver rejected any attempt to resolve the other backend, and confirmed the selected backend was resolved (run `20261226T182634013Z-93966-wo7gkr`, two cases). This is a resolver smoke test, not a full build or typecheck.
