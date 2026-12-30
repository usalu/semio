# Trinity cold Vite stage

The jw stage composes the ju Trinity Vite configuration with a local bootstrap inventory using shared asset providers and a required held projection for local inventory. The ordinary inventory is imported only for nonlocal mode using a computed file URL to avoid static bundler resolution of ignored generated modules. The stage also adds a source-level cold import regression.

Repo test-file run 20261228T034916532Z-83886-1lnaje passed (1 test, 3 assertions). This checks configuration source structure only; actual Vite cold local and ordinary-mode module loading remain unverified. No stage overlay or heavy build ran.
