# Verify the installed DWG Pages receipt

After the publisher succeeds, the checkout owns `.static-site.json`. Its publication receipt has already been compared to the exact preview used by Chromium. Validate the installed bytes and file roster from the actual receipt before reporting a commit-ready path. The root checkout paths `.git`, `CNAME`, `README.md`, and the receipt itself are outside the receipt's managed file list. Unexpected nested dotfiles are still part of the checkout roster.

A `Browser-proven DWG preview` reported during failed strict staging is distinct. It keeps the browser-tested preview for inspection without effecting the Pages installation. The direct exact-checkout validation applies only after successful publisher exit.

Run the checkout verification after the release reports successful staging:

`repo tools exec --light bun -- '<ticket>/verify-dwg-checkout.mjs' /Users/ueli/Documents/dwg.semio-tech.com`

It validates the current release identity and entry points, hashes the installed regular files, checks lengths, and compares the full installed roster to the receipt. The synthetic fixture passed four tests for the correct installation, byte substitution, missing assets and an unexpected file in a release directory (run `20261228T135654104Z-22520-g4yfdq`). Both the checker and this run used only synthetic data. The real Pages checkout was not used as a fixture.
