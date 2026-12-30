# Public React UI workspace source

The sealed preflight child refused `@semio-tech/ui-react@absent -> installed` in `20261227T062829083Z-22804-zossm5`. The actual workspace symlink resolved to the React UI package's `🟦️.tsx` export, which was the only specifier in the current direct preflight capture reported as absent (`20261227T063154843Z-36874-y0p5pl`). The existing resolver admitted only private workspace manifests. The UI package is public.

The authorizer policy now names the public package root specifier and its exact manifest path. Resolution still requires captured concrete workspace membership, the package's exact name and declared export, and agreement between physical resolution and the captured target. The package remains public. Other public owners and unlisted subpaths are refused.

Ajv and independent SQLite passed the expanded corpus with 41 assertions in `20261227T063320322Z-41970-8bwilb`. The direct preflight capture resolved all 19 observed import sites to the captured workspace `🟦️.tsx` source in `20261227T063357588Z-43666-atff56`. The larger task closure was captured fully in `20261227T063357581Z-43667-654ssa` and was verified again by both syntax gates after fixing the four existing JSX key-order warnings.
