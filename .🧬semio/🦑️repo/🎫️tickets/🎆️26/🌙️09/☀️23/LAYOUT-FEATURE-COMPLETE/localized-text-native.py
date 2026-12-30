from pathlib import Path
import subprocess
import sys

export, ticket, output = map(Path, sys.argv[1:4])
generated = ticket / '🗑️generated' / 'localized-text-native'
generated.mkdir(parents=True, exist_ok=True)
pdf = export / '📕️pdf-png-and-package-encoding'
locations = {
    'face': export.parent / '🎬️scene' / '🔤️text-fonts' / '🖋️bundled-face' / '🦀️.rs',
    'unicode': pdf / '🔤️unicode' / '🦀️.rs',
    'font_descriptor': pdf / '🔤️font-descriptor' / '🦀️.rs',
    'semantic_text': pdf / '📝️text' / '🦀️.rs',
}
wrapper = generated / 'witness.rs'
wrapper.write_text(''.join(f'#[path = "{path.resolve()}"] mod {module};\n' for module, path in locations.items()) +
    (ticket / 'localized-text-native.rs').read_text())
binary = (generated / 'localized-text-native').resolve()
subprocess.run(['rustup', 'run', 'nightly-2026-07-20', 'rustc', '--edition=2021', '-Adead_code',
    '-o', str(binary), str(wrapper)], check=True)
subprocess.run([str(binary), str(output)], check=True)
