"""🔗 Finish an interrupted native test link using the completed codegen units."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from tempfile import TemporaryDirectory

generated = Path(__file__).resolve().parent / '🗑️generated'
transport = sys.argv[1:] == ['--transport']
record = json.loads((generated / ('transport-link' if transport else 'registered-link') / 'command.json').read_text())
args = record['args']
objects = Path(args[2]).parent
if not Path(args[1]).is_file():
    args[1] = str(max(objects.glob('rustc*/symbols.o'), key=lambda item: item.stat().st_mtime))
link_only = transport or sys.argv[1:] == ['--link-only']
binary = generated / ('pdf-registered-updated-stock' if link_only else 'pdf-registered-current-stock')
if transport:
    binary = generated / 'pdf-registered-transport'
args[args.index('-o') + 1] = str(binary)
with TemporaryDirectory(prefix='link-stock-', dir=generated) as stock:
    directory = Path(stock)
    pending = {i: Path(arg) for i, arg in enumerate(args) if str(generated) in arg and arg.endswith(('.o', '.rlib'))}
    until = time.monotonic() + 180
    while pending and time.monotonic() < until:
        for index, source in list(pending.items()):
            if not source.is_file():
                continue
            retained = directory / (str(index) + source.suffix)
            os.link(source, retained)
            args[index] = str(retained)
            del pending[index]
        if pending:
            time.sleep(1)
    if pending:
        sys.exit(f'Missing native dependencies {pending}')
    font = 'registered_pdf_reassigns_embedded_font_and_saves_with_browser_stock'
    thesis = 'registered_bachelor_thesis_opens_edits_saves_and_reopens_like_the_reference_readers'
    link_log = 'updated-registered-link.log' if link_only else 'font-thesis-link.log'
    if transport:
        link_log = 'transport-link.log'
    with (generated / link_log).open('w') as log:
        subprocess.run(args, cwd=record['cwd'], stdout=log, stderr=log, check=True)
        expected = ['media_in_of_a_small_pdf_reaches_its_mount_through_the_real_runtime_under_the_interactive_grant',
                    'media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally'] if transport else [font, thesis]
        listing = subprocess.check_output([binary, '--list'], text=True)
        names = {row[:-6].split('::')[-1] for row in listing.splitlines() if row.endswith(': test')}
        for case in expected:
            if case not in names:
                sys.exit(f'Relinked executable lacks its required test {case}')
            print(case, file=log)
if link_only:
    sys.exit(0)
root = generated.parents[7]
manifest = next(root.glob('✏️s/*plugins/*stdio/*artifacts/*pdf/*standards/*1.7/*subsets/*base/*schema/*snapshot/*tests/*pdf-snapshot-value/*packages/*rust/Cargo.toml'))
status = 0
for case, logfile in [(font, 'fontref-registered-binary.log'), (thesis, 'thesis-source-binary.log')]:
    with (generated / logfile).open('w') as log:
        run = subprocess.run([binary, case, '--nocapture'], stdout=log, stderr=log,
                             env=dict(os.environ, CARGO_MANIFEST_DIR=str(manifest.parent), RUST_MIN_STACK='67108864', SEMIO_PDF_REAL_WORLD_DIR=str(generated / 'thesis-close-event')))
        print('exit', run.returncode, file=log)
        status = status or run.returncode
sys.exit(status)
