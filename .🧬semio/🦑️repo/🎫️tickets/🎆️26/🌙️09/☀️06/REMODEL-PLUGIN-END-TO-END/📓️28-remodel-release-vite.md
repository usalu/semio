# Remodel release configuration

Remodel now follows the split used by the Flow variant. Its development entry uses the
development Vite configuration and its explicit release entry uses the release
configuration. Both receive the same variant inventory, empty session-factory list,
and browser entry from one function. Independent esbuild input traces include the
activation Vite plugin in serve and exclude it from release.

The official local-bundle script exports `SEMIO_LOCAL_SITE=1`; the static release case
may export `SEMIO_STATIC_SITE=1`. Both make the release define
`import.meta.env.VITE_S_BROWSER_STORE` as `"1"` so the shell binds its canonical
Documents library once the browser data-directory check agrees. Neither flag is
assumed for general distribution. The actual Vite fixture compiled and evaluated the
same dynamic meta-environment lookup pattern used by the shell in all four cases.

Seven tests passed, including the independent esbuild input traces and four Vite output
evaluations. This verifies choice and injection, not delivery, native startup or storage
capacity on the authored candidate.
