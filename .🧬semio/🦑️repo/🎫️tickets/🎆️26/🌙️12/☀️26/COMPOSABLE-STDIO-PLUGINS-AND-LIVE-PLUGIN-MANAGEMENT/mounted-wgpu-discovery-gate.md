# WGPU mounted discovery gate

The WGPU Marketplace starts discovery asynchronously, clears the previous Hub snapshot and publishes a new snapshot when discovery settles. The mounted verification previously waited only for the cancellation control to be absent immediately after input. With delayed input processing, absence meant the refresh had yet to begin, and the next step tried to page through an empty Marketplace.

The mounted verifier now installs the existing progress observer before triggering Hub refresh. It waits for the fresh cancellable phase and successful settlement before using accessible group actions, and preserves the same document check. The same observer drives the load, reload, and unload checks. A failed discovery becomes a terminal verification error before the test looks for group rows.

The browser fixture made discovery asynchronous and added a terminal discovery error. Chromium reproduced early paging before the change (`20261228T035754813Z-89685-mqrtdd`). After the change, Chromium passed all five fixture groups in the normal and windowed Marketplace and rejected the independent discovery and reload failures (`20261228T035826400Z-90657-13u0lr`). The independent SQLite and HTTP roster checks also passed. This checks the production test driver on a controlled fixture. The real mounted release remains downstream of descriptor publication.
