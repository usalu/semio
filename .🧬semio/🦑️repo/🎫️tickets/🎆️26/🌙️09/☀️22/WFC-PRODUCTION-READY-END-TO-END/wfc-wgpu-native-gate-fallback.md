# WGPU Native Gate Fallback

The existing R5 renderer build is making progress. This fallback is prepared only; neither its separate launcher nor renderer has been linked or started. Use it only after the current R5 build has finished or has been explicitly stopped, and after the parent coordinates capacity. Preserve its logs and completed artifacts.

The ticket launcher accepts either its unchanged Cargo route or exactly `tools exec --light bun -- <canonical ticket script> build prototype`. The renderer script path must resolve to this ticket's real `wfc-wgpu-build.ts`. Its production `wait_exact` requests 4096 MiB, uses the standard ledger, policy, cancellation and monitored child; it does not inherit the historical Cargo queue timestamp. It does not modify the policy, write the ledger directly, disable monitoring, or admit a competing renderer.

The following link uses the actual p51566 release artifacts and toolchain used by the earlier launcher. The retained artifact map and symlink farm must still exist; inspect them if the repository's normal garbage collection has reclaimed them. It is not a tested link of the amended source yet.

```sh
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END'
R='/Users/ueli/.local/share/semio/repo/g/9cbd239f40743fea3043336f2a87ff76ee46f4041dde9b994c18244ecf730b30/repo'
D="$T/🗑️generated/wfc-patched-gate-library-artifacts"
SEMIO_REPO_SELF_REINSTALL=off LANG=en_US.UTF-8 "$R" capacity run --memory=1280 -- /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc --edition=2021 "$T/wfc-native-gate-launcher.rs" -L "dependency=$D" --extern "semio_framework_capacity_ledger=$D/libsemio_framework_capacity_ledger-36df69a80a26a06d.rlib" --extern "semio_framework_capacity_run_admission=$D/libsemio_framework_capacity_run_admission-3a5691ca2a8cccd5.rlib" --extern "semio_framework_capacity_run_request=$D/libsemio_framework_capacity_run_request-33d60eceec0215fa.rlib" --extern "semio_framework_repo_fleet_status_readers=$D/libsemio_framework_repo_fleet_status_readers-d7974b95c3240e57.rlib" --extern "semio_framework_repo_cli_launcher_context=$D/libsemio_framework_repo_cli_launcher_context-ac09f00134db139a.rlib" --extern "semio_framework_repo_tool_process=$D/libsemio_framework_repo_tool_process-a3a75e8208b66f30.rlib" --extern "semio_framework_repo_capacity_command=$D/libsemio_framework_repo_capacity_command-894b217adccbf850.rlib" --extern "serde_json=$D/libserde_json-9db9348e9d927d46.rlib" -o "$T/🗑️generated/wfc-wgpu-native-gate-launcher" > "$T/🗑️generated/wfc-wgpu-native-gate-link.log" 2>&1
```

Once the link succeeds and the parent authorizes a fallback run, from the repository root:

```sh
SEMIO_REPO_SELF_REINSTALL=off LANG=en_US.UTF-8 "$T/🗑️generated/wfc-wgpu-native-gate-launcher" "$R" tools exec --light bun -- "$T/wfc-wgpu-build.ts" build prototype > "$T/🗑️generated/wfc-wgpu-native-gate-build.log" 2>&1
```

Record the source identity and actual grant and resulting renderer receipt. A failure to acquire capacity or a reclaimed artifact is a failure, not permission to override the governor. Existing artifact selection is recorded in `🗑️generated/wfc-patched-gate-library-artifacts.json`; the former successful gate link is recorded in `🗑️generated/wfc-native-gate-link-r5.log`.
