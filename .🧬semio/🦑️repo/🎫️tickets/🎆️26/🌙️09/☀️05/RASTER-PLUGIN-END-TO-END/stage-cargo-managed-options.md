# Stage Cargo managed options

Stage Cargo now parses optional --parallelism=<positive integer> and --capture=<nonempty file> before its -- separator and forwards them before the nested repo cargo separator, without changing direct Cargo's admission or receipt checks. A relative capture path is resolved from the caller's working directory before the managed door changes cwd. The options are declared in the stage schema and both official help catalogues.

Red: 20261213T132607512Z-4533-fs1m39 rejected --parallelism. Green: 20261213T132931059Z-7340-e1yero covers both overlay and live door forwarding, CLI and direct ingress, omitted options in previous tests, invalid values and original Cargo arguments. Additional existing live-door and cancellation tests passed in 20261213T132903259Z-6907-ld4xb4 and 20261213T132903266Z-6908-nynm8f. English and German stage help snapshot sections match their generator in 20261213T132938277Z-7423-q06ua8.

The overall checked-in help snapshot test 20261213T132903265Z-6906-hgx5ti remains red because the existing snapshot lacks unrelated current serve help entries (496 generated lines); the stage sections alone were updated and verified. No full build or service restart was performed, so a sealed repo implementation may need its normal source refresh.

Invocation:
repo stage cargo <stage> --store=shared --configuration=prototype --parallelism=1 --capture=<absolute-receipt-path> -- <cargo subcommand and arguments>
