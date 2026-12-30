# Installed Pages verification

The existing `make-site.py` tests verify the sealed source, dry run, installation, preservation, conflicts and retry, but did not independently verify every file of an already installed checkout. The ticket-only `verify-installed-pages.mjs` now does so without writing to either tree; `verify-installed-pages-oracle.py` is an independent Python implementation.

Both validate the complete source site seal, project the installer's entry page, assets, generated 404, CNAME and .nojekyll, require an exact matching deployment manifest, and hash every expected installed file. They ignore the physical `.git` directory, `.gitattributes`, `.gitignore`, `README.md`, and files below `.github/workflows/`; CNAME is checked against the requested host. Other extra files fail verification. This is intentionally stricter than the installer, which preserves arbitrary unowned files. Source-only build records and alternate/generated source entries follow the installer's projection rules. Nonregular entries and symlinks are refused.

The Node check rechecks the full source seal after hashing the checkout, checks per-file identity/size/mtime while reading, and rechecks the manifest. Neither implementation locks the checkout; concurrent changes between individual checks cannot be ruled out. The supplied seal must itself be the audited seal for the intended release; this checker does not independently bind it to a Cargo receipt or deploy anything.

`verify-installed-pages.test.mjs` passed against a disposable checkout created under the ticket's generated directory. Both independent checkers accepted an actual installer output, preserved README/workflow, and a completed retry after a simulated partial replacement; both rejected tampered/missing assets, unapproved extra files, changed CNAME, bad manifest, modified source seal, an unexpected GitHub file, and a symlink where supported. The actual Pages checkout was listed read-only and was not changed. No browser or Cargo run was started.

Usage after installation, with the exact source and audited seal:

```sh
repo tools exec --light node -- <ticket>/verify-installed-pages.mjs <sealed-site> <Pages-checkout> <site-seal.json> pdf.semio-tech.com
repo tools exec --light python3 -- <ticket>/verify-installed-pages-oracle.py <sealed-site> <Pages-checkout> <site-seal.json> pdf.semio-tech.com
```

The optional host defaults to `pdf.semio-tech.com`. Test with `repo tools exec --light node -- --test <ticket>/verify-installed-pages.test.mjs`.

The focused Chromium harness now also accepts `--installed` to serve the actual Pages checkout on a fresh isolated loopback origin. It checks the entire installed tree against the captured stage before and after the edit, download and reopen journey. Its read-only verification mode passed for the 245-file stage and 241-file checkout, and duplicate invocation flags were refused. The existing browser result still belongs to the sealed staging site. The installed browser run is separate.

## GitHub size preflight recheck

At 05:53 UTC the installed deployment manifest listed 241 regular files totaling 120,546,938 bytes. The largest was the bundled Flow engine WebAssembly file at 33,266,052 bytes. Both measurements fit GitHub's published Pages site limit and Git's individual file limit. [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits), [GitHub file size limits](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github#file-size-limits)
