# Fleet archive restoration

The existing built-artifact tests recreated valid signed fleet records but fell back to local builds after tar reported an invalid archive. The diagnostic checked a mirrored record with the production manifest reader and traced the failure to extraction. GNU tar listed all three stored archives directly. Writing the decompressed bytes into the child through Bun's pipe failed with `EPERM` in this environment.

The install owner now verifies each compressed archive with bounded positional reads. It passes the same open file to tar after verifying the indexed length and SHA-256, and checks the file for changes before and after extraction. The existing manifest signature, archive index, checkout fingerprint, and installed-tree checks remain in the restore path.

All seven original built-artifact tests passed with 42 assertions in `20261220T134538203Z-16-kw2e1o`, including restore across different store roots, cache repair, release node members and publication ownership. The fixture used two temporary store roots. The configured shared fleet endpoint has separate availability and reachability requirements.

Eight additional registered restore laws passed with 128 assertions in `20261220T134758886Z-13-3z1hmw`. They cover independently listed tar members, corrupted archives and cleanup, cancellation, unavailable inode census, linked checkout relocation and the second machine's zero-install result.
