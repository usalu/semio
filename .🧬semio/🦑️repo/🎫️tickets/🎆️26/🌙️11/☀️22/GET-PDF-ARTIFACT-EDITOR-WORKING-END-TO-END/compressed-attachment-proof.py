"""📎 Independently verify decoded attachment bytes and saved PDF evidence."""
import hashlib
import json
import sys
from pathlib import Path
import fitz
from pypdf import PdfReader

SIZES = {'small': 32, 'large': 786469}

def digest(data):
    return hashlib.sha256(data).hexdigest()

def expected(mode):
    size = SIZES[mode]
    return (b'abcd' * ((size + 3) // 4))[:size]

def inspect_pdf(path, mode, require_flate=False):
    wanted = expected(mode)
    with fitz.open(path) as document:
        if len(document) != 1 or document.embfile_names() != ['sample.bin']:
            raise ValueError('MuPDF attachment inventory mismatch')
        native = document.embfile_get('sample.bin')
    reader = PdfReader(path, strict=True)
    if len(reader.pages) != 1 or set(reader.attachments) != {'sample.bin'}:
        raise ValueError('pypdf attachment inventory mismatch')
    values = reader.attachments['sample.bin']
    if len(values) != 1 or values[0] != wanted or native != wanted:
        raise ValueError('reader payload mismatch')
    names = reader.trailer['/Root']['/Names']['/EmbeddedFiles']['/Names']
    stream = names[1].get_object()['/EF']['/F'].get_object()
    filters = stream.get('/Filter', [])
    filters = [str(filters)] if isinstance(filters, str) else [str(value) for value in filters]
    if require_flate and '/FlateDecode' not in filters:
        raise ValueError('source is not Flate compressed')
    return {'readers': ['pymupdf', 'pypdf'], 'bytes': len(wanted), 'sha256': digest(wanted), 'pdfSha256': digest(path.read_bytes()), 'filters': filters}

def pages(path):
    with fitz.open(path) as document:
        mu = [{'text': ' '.join(page.get_text().split()), 'width': round(page.rect.width, 3), 'height': round(page.rect.height, 3)} for page in document]
    reader = PdfReader(path, strict=True)
    py = [{'text': ' '.join((page.extract_text() or '').split()), 'width': round(float(page.mediabox.width), 3), 'height': round(float(page.mediabox.height), 3)} for page in reader.pages]
    return {'pymupdf': mu, 'pypdf': py}

def run(command, args):
    if command == 'reconcile':
        root, prior = Path(args[0]).resolve(strict=True), Path(args[1]).resolve(strict=True)
        def owned(relative):
            path = root / relative
            resolved = path.resolve(strict=True)
            if resolved != path or not resolved.is_file():
                raise ValueError(f'unowned evidence: {relative}')
            limit = 2 * 1024 * 1024 if relative == 'journey.json' else 16 * 1024 * 1024
            if resolved.stat().st_size > limit:
                raise ValueError(f'oversized evidence: {relative}')
            return resolved
        rows = json.loads(owned('journey.json').read_text())
        reports = []
        for locale in ('en', 'de'):
            for mode in ('small', 'large', 'cancel'):
                title = f'{locale}: compressed attachment {mode}'
                found = [row for row in rows if row.get('step') == title]
                console = [row for row in rows if row.get('step') == f'{locale} compressed attachment {mode}: no console errors beyond known noise']
                if len(found) != 1 or found[0].get('pass') is not True or len(console) != 1 or console[0].get('pass') is not True:
                    raise ValueError(f'missing or failed verdict: {title}')
                detail = found[0].get('evidence', {})
                if detail.get('phase') != 'complete' or detail.get('error'):
                    raise ValueError(f'incomplete evidence: {title}')
                if mode == 'cancel':
                    notices = {'en': 'Opening “large.pdf” was cancelled; nothing was opened.', 'de': 'Das Öffnen von „large.pdf“ wurde abgebrochen; es wurde nichts geöffnet.'}
                    if not isinstance(detail.get('notice'), dict) or detail['notice'].get('text') != notices[locale]:
                        raise ValueError('missing localized cancellation notice')
                    observed = run('previous', [str(prior), str(owned(f'{locale}-compressed-cancel-previous.pdf'))])
                    if detail.get('previous') != observed:
                        raise ValueError('prior document evidence mismatch')
                else:
                    if not detail.get('notice', '').startswith('shell.documentTransfer.file-opened|'):
                        raise ValueError('missing opened notice')
                    source = owned(f'compressed-attachment-fixtures/{mode}.pdf')
                    download = owned(f'{locale}-compressed-{mode}.bin')
                    saved = owned(f'{locale}-compressed-{mode}-saved.pdf')
                    observed = {'download': run('download', [str(source), str(download), mode]), 'saved': run('inspect', [str(source), str(saved), mode])}
                    if detail.get('download') != observed['download'] or detail.get('saved') != observed['saved']:
                        raise ValueError('download or saved PDF evidence mismatch')
                reports.append({'locale': locale, 'mode': mode, 'proof': observed})
        return {'schema': 'semio.pdf.compressed-attachment-evidence/v1', 'reports': reports}
    if command == 'inspect':
        source, saved, mode = Path(args[0]), Path(args[1]), args[2]
        return {'source': inspect_pdf(source, mode, True), 'saved': inspect_pdf(saved, mode)}
    if command == 'download':
        source, downloaded, mode = Path(args[0]), Path(args[1]), args[2]
        proof = inspect_pdf(source, mode, True)
        data = downloaded.read_bytes()
        if data != expected(mode):
            raise ValueError('download byte mismatch')
        return {'source': proof, 'download': {'bytes': len(data), 'sha256': digest(data)}}
    if command == 'previous':
        before, after = Path(args[0]), Path(args[1])
        original, saved = pages(before), pages(after)
        if original != saved or len(original['pypdf']) != 2:
            raise ValueError('previous document page evidence changed')
        return {'readers': ['pymupdf', 'pypdf'], 'pages': original, 'sourceSha256': digest(before.read_bytes()), 'savedSha256': digest(after.read_bytes())}
    raise ValueError('unknown proof command')

if __name__ == '__main__':
    print(json.dumps(run(sys.argv[1], sys.argv[2:])))
