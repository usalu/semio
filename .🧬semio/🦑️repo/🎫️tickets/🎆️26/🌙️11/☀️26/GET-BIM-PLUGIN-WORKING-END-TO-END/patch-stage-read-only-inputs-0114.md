# Patch-Stage Read-Only Input Pins

The schema now accepts optional `inputs: [{path, sha256}]`, in addition to patched `files`. Input paths must be owned relative regular files, bounded together with changed preimages, and cannot duplicate or overlap changed paths by name or physical identity. Symlinks and multi-link regular files are refused. The existing stable-file reader checks identity, size and timestamps across its read. The descriptor digest covers the pins. Inputs are not added to the changeset or written as patch entries.

The reader checks input bytes against the live source on initial read and `verify`, and the stage owner validates the actual built overlay input just before handing the overlay to Cargo. Input paths participate in excluded-path walk planning, without becoming staged writes. Normal descriptors without `inputs` remain valid.

The red test `20261211T011128169Z-14817-w7ktlj` exposed the missing verification API. Final direct-source `20261211T011417738Z-17483-mroe1m` passed seven focused tests and 92 assertions, including SQLite set-oracle cases, source and overlay drift, paths, links, aliases and a small owned overlay that refused before its fake Cargo port. No actual product stage, Cargo, compiler or explicit promotion ran. Source hashes are stage owner `f3a0bcbad41fcdddad8fdbab97dfccc1c07b2c98f29a27079a4d1f26c9743402`, reader `1a76a4e49e96c606fb16a579a9380f93bcdcc4ebc7e263ee3449abded51bbc34`, schema `1e66fc20311055f01b8129072d67b6b02785762e624b492491ead44a2f6f8fef`.

This check is not a filesystem-wide write lock: changes after the final check or metadata-preserving concurrent writes are not excluded by the existing stable-read contract. Installed sealed selection and the actual pinned product stage remain unverified.
