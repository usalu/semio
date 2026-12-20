# Launcher native operation routing

The standalone serve command calls semio_framework_repo_cli_launcher_context::native_build_operation_index, while live launcher context lacked that export. The equivalent function already exists in the live CLI entrypoint and in g1-m04's launcher-context source (peer read 20261220T101610901Z-25624-fvhj2v). Added the exact same function to the launcher context without replacing the containing file or changing concurrent entrypoint code.

Added a language-neutral eight-case argument fixture and a Rust unit test covering direct and build-prefixed operations, separated and equals-form selectors, service options and incomplete selectors. An independent Python implementation checked all eight fixture results (run 20261220T101720632Z-27243-oo6wvm). A source comparison confirmed the new body matches both the live entrypoint and peer function. The Rust test and Cargo build were not run; full compilation remains pending.
