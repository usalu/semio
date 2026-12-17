# Native compiler temporary paths

The native compiler launcher used the Unix broker socket path budget on every host. A long but valid Windows temporary path could move the launch directory to `/tmp` even though the Windows broker uses a named pipe. Startup also searched literal `/tmp` for abandoned sessions on Windows.

The launch now applies the socket-path fallback only on Unix and keeps the configured Windows temporary root. The abandoned-session sweep uses the actual temporary root and adds the short Unix root only on Unix when it is a separate path. Jobserver and named-pipe naming continue to use the admitted session directory.

Repo run `20261217T042707096Z-58008-d2kye3` compiled and executed the exact current Rust path selector under a 256 MB reservation. Its portable corpus exercised 99-byte and 100-byte Unix endpoints, multibyte names, and Windows endpoints up to 180 bytes. All six rows agreed with the independent SQLite byte-count oracle. The Rust probe ran on macOS and used disposable ticket scratch. Actual Windows process startup was outside this verification.

The latest dedicated placement source still requires the existing original directory receipt and the selected case-sensitive APFS mount. Fresh issuance still needs compatible paid physical backing, the original placement writer, and a durable backing-to-mounted-volume receipt. This reliability change did not request storage provisioning.
