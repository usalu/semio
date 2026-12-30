# Packed Grid2D two-tab acceptance

`grid2d-packed-two-tab.ts` takes a candidate directory, exact publication receipt SHA-256, `chromium` or `webkit`, and `en` or `de`. It validates the candidate receipt and files through the repository promotion reader and serves only that packed directory over loopback. A fresh same-origin browser context opens the public Grid2D route in two tabs. The first tab creates and pins a unique tile using staged editor commands and waits for the saved indicator. The second tab must open as a browser follower with the actual Grid2D viewer canvas and no create-tile command. It activates the visible, localized takeover control with the keyboard; the former writer must become a follower and lose that editor command, and the new writer must export the entire exact snapshot previously saved by the first. The new writer then creates a second tile, saves, reloads the same public route, and must export its complete new snapshot unchanged. Browser page and resource failures fail the run. Viewer evidence and a result receipt are stored in this ticket’s `🗑️generated/grid2d-two-tab`. No internal store, lock, host API, injected editor state or Pages checkout is used.

Run from the repository root after a candidate exists:

```text
repo tools exec --light bun -- <ticket>/grid2d-packed-two-tab.ts <candidate-directory> <receipt-sha256> chromium en
repo tools exec --light bun -- <ticket>/grid2d-packed-two-tab.ts <candidate-directory> <receipt-sha256> webkit de
```

The public takeover control is implemented in the browser save-state UI; the probe reports a missing viewer, control, edit, or export as a failure rather than substituting a synthetic app. It verifies saved same-origin browser handoff and reopen, not cross-device sync or offline navigation. The neutral four-case witness passed the TypeScript implementation and independent SQLite JSON oracle under Ajv schema validation in repo run `20261227T081733725Z-27815-8dj0ij`. The runner resolved its imports and refused absent candidate/receipt in `20261227T081938814Z-34710-rf70ue` and `20261227T082021064Z-36994-da1l9q`. No actual packed candidate browser run has occurred yet.
