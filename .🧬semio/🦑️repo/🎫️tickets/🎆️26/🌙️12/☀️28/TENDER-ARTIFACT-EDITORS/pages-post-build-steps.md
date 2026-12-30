# Native Tender candidate after build

The generated baseline has been created and independently validated against the static-site Receipt schema (Ajv): 15 exact historical files. It is for the sibling checkout, not evidence of the new build. The ticket-local candidate contains only a CNAME, README and a `.git` sentinel file identifying it as disposable; it is not a Git repository and does not touch the actual Pages checkout.

The current canonical products root is `/Users/ueli/Documents/semio/.cache/b/p/m`. The selected Vite owner is `os-dev:local-site:tender:react`; its current derived path is `/Users/ueli/Documents/semio/.cache/b/p/m/vite/release/611a2a93f7b5b89e/out`. It was absent at this inspection. The local site run was still waiting for memory; do not run the following until its actual current-source build and held publication have completed successfully. If machine placement or source changes, derive the path again through `repositoryCachePartitionRootDataV1` and `viteStorageLayoutV1` rather than guessing. The static-site owner acquires and rechecks the actual artifact lease and validates the Tender/Layout descriptor requirements.

From the semio root, after successful build, set the following values in the shell:

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS"
C="$T/🗑️generated/tender-site-candidate"
S="$PWD/.cache/b/p/m/vite/release/611a2a93f7b5b89e/out"
B="$T/🗑️generated/tender-pages-baseline.json"
```

Pack and install only into the disposable candidate. This creates `$C/.static-site.json` from the exact published candidate:

```sh
repo dev static-site tender "$S" "$C"
```

Serve that candidate on loopback in a separate terminal, then run the packed HTTP/browser checks against it. Stop the serving command after the smoke test:

```sh
repo dev static-site serve "$C" 8799
repo tools exec bun -- "$T/verify-integrated-pages.mjs" http://127.0.0.1:8799/
```

Only after smoke succeeds, the candidate's `.static-site.json` is the distribution-scope `--verified-preview` receipt. The sibling still needs its separate historical baseline. The installer will recheck both the held source and every baseline file before promotion. First inspect its dry-run report:

```sh
repo dev static-site tender "$S" "$PWD/../tender.semio-tech.com" --baseline "$B" --verified-preview "$C/.static-site.json" --dry-run
```

When the intended promotion is authorized, the same command without `--dry-run` performs the journalled checkout update. It preserves `.git`, CNAME and README. It is a local Pages checkout update, not a commit, push or live deployment. The exact candidate/source/receipt must remain unchanged between smoke and promotion; the installer checks that condition. No packaging, browser smoke, or sibling update has yet been performed.
