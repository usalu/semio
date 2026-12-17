"""🔌 Attach the exact guarded SVG writer to the real native scene test crate."""

import hashlib
import json
from pathlib import Path
import zipfile


def attach_svg_writer(stage, root, out, cache, args):
    """🎨 Build the writer and its owned storage modules alongside the scene job."""
    digest = hashlib.sha256(stage.read_bytes()).hexdigest()
    assert digest == 'a214282e4cd27df2eb87b561a13ea3ed4b539fca14a135ee738c2e5f6083be7b'
    with zipfile.ZipFile(stage) as archive:
        entry, = [name for name in archive.namelist() if '/🎨️svg/' in name and name.endswith('/🧵️write/🦀️.rs')]
        writer = archive.read(entry).decode()
    tests = '#[cfg(test)]\n#[path="🧪️tests/🦀️.rs"]\nmod tests;'
    assert writer.count(tests) == 1
    writer_path = out / 'svg-writer.rs'
    writer_path.write_text(writer.replace(tests, '') + '''
impl SvgWriteJob {
    pub(crate) fn fixture_encoding_pending(&self) -> bool {
        self.phase == 21 && self.owners.encoder.as_ref().is_some_and(|encoder| !encoder.0.output_ready())
    }
}
''')
    export = root / Path(entry.removeprefix('tree/').split('/🧵️serializers/', 1)[0])
    modules = {
        'byte_writer': export.parent / '🧵️write/🦀️.rs',
        'writer_work': export / '🧵️serializers/🎟️work/🦀️.rs',
        'svg_writer': writer_path,
    }
    for alias, package, identifier in [
        ('semio_framework_2d', 'semio-framework-2d-retire', '44dadccb27b39138'),
        ('semio_framework_value_persistent', 'semio-framework-value-persistent', '659d60560da7bc75'),
    ]:
        stem = cache / package / identifier / 'out' / f'lib{package.replace("-", "_")}-{identifier}'
        for extension in ('.rlib', '.rmeta'):
            library = stem.with_suffix(extension)
            assert library.is_file(), library
            args.extend(('--extern', f'{alias}={library}'))
    print(f'SVG writer stage {digest}, body {hashlib.sha256(writer.encode()).hexdigest()}', flush=True)
    return '\nextern crate self as semio_s_artifact_draw_drawing_io;\n' + '\n'.join(
        f'#[path={json.dumps(str(file), ensure_ascii=False)}] pub mod {name};'
        for name, file in modules.items()
    )
