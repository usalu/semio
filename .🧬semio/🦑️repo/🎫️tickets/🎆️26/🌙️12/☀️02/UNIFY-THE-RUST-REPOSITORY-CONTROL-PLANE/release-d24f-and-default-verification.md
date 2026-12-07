# Release d24f and default tool verification

The registered release captured d24f6d230ad0a5e861f67c3e512329708263726a437d988ba0a2668c06742013 from the shared checkout. Capture took 152 seconds across three observations while source files were changing. The source receipt covers 174,695 files and 1,719 MiB. The six selected material digests match both the sealed rows and the physical checkout, including Cargo.lock and the resident Inputs command. Cargo has emitted 160 artifact records. Publication and public qualification are pending. [Build](🗑️generated/routes/search-addon-release-0743.log) · [Sealed materials](🗑️generated/routes/d24f-release-source.json)

The release got past its compiler space wait after verified compression of ticket-local artifacts. The compression preserves each executable's path, content digest, ownership, permissions and modification time and skips open files. [Maintenance output](🗑️generated/routes/release-0743-packed-maintenance.log)

The benchmark can now compare two source-verified release binaries with identical compiler profiles and authenticated documents. A repeatability control tested the same optimized binary on both sides in 16 alternating runs. The two median timings were 79.52 and 72.03 ms. These figures show how much apparent difference host activity can introduce. [Control](🗑️generated/routes/cc960-release-comparator-control.json)

Native default tool selection now reads the same ordered all-tools group as the retained implementation, applying platform eligibility only to implicit selection. The authored group has 22 members on macOS. Linux and Windows omit Micromamba. The full public comparison checks row order, message and exit status in English and German. Native compile and public verification remain pending. This change postdates the registered source capture.

## Windows tool lookup

The previous native frontend declined every Windows request that needed a Node or Rustup PATH lookup. The implementation now checks the Node bootstrap path, home bin, ProgramW6432 and ProgramFiles locations, then PATH in authored order. Tests cover drive-relative and UNC environment values, prerelease pins, mixed separators and parent-directory normalization. The retained TypeScript implementation passed the shared vectors and the default-group reference on macOS (12 assertions). Native Rust laws and a physical Windows run are pending. The registered release source predates these changes. [Reference receipt](🗑️generated/routes/host-group-windows-locations-reference.log)

Three concurrent tool-verification requests now share one pending frontend link. The underlying Rust tests for the report and Print protocol have separate targets.

## Physical public verification on macOS

The newly linked CLI (SHA-256 `892c75c86ca1349dafec08e839c094428363179453b701e0b7cce0894914cc0c`) served the unqualified `repo tools verify` command natively. In English and German, all 22 catalogue rows appeared in the expected order. Both exit codes and every output line preceding the runtime footer matched the retained public executable. Phase receipts identify the native route, and the grant-cleanup check passed for both runs. The separate Rust test binary passed all nine laws. Physical Windows qualification is still open. [Public comparison](🗑️generated/routes/default-verification-installed.log) and [Rust laws](🗑️generated/routes/default-and-windows-native-laws.log).

The d24f release candidate ended before publication when the generated-source audit rejected the CLI crate boundary. The linked proof executable above is from the shared focused build. The qualified release remains cc960cabb08e.

The public no-operand command also received SIGINT during its admitted Chromium probe. It returned 130, suppressed the partial group report, reaped the probe child, and released the grant. [Default-command cancellation](🗑️generated/routes/default-public-active-cancellation.log).
