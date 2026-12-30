from pathlib import Path
import shutil, subprocess
root=Path.cwd()/'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
rustc=shutil.which('rustc') or str(next(Path.home().glob('.rustup/toolchains/*/bin/rustc')))
for pattern in ['🌉️program-bridge-entry/🦀️.rs','🧾️settlements/🦀️.rs','🧳️wasm-program-exchange/🦀️.rs','🛰️background-settle/🦀️.rs','🏊️kernel-pool/🦀️.rs','🧭️pumps/🦀️.rs','🔐️native-query-replies.rs','🔒️publication-barrier.rs','📄️typed-result/🦀️.rs','🚀️turn-dispatch-and-pool-runner/🦀️.rs','📬️kernel-replay-client/🦀️.rs','🫧️surfaces/🧬️component/🦀️.rs','🐙️state/🧩️session-and-topology/🦀️.rs','📨️dispatch-app-switch/🦀️.rs','🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs','🫙️wgpu-guest-blob-doors/🦀️.rs']:
    path=next(root.rglob(pattern))
    subprocess.run([rustc,'--edition=2024','-Z','parse-crate-root-only=yes',str(path)],check=True)
staging=next(root.rglob('🐚️Shell/🎯️targets/🧊️wgpu/📥️staging'))
for path in staging.rglob('*.rs'):
    text=path.read_text()
    if any(key in text for key in ('replace_session(', 'replace_spawned_session(', 'replace_window_body(', 'replace_spawned_body(', 'revoke_native_window_scopes(')):
        subprocess.run([rustc,'--edition=2024','-Z','parse-crate-root-only=yes',str(path)],check=True)
print('native changed Rust sources parsed')
