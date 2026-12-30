"""🧪 Detached compressed attachment proof, including negative byte controls."""
import importlib.util
from pathlib import Path
from tempfile import TemporaryDirectory
import fitz

root=Path(__file__).parent
spec=importlib.util.spec_from_file_location('compressed_proof', root/'compressed-attachment-proof.py')
proof=importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)
generated=root/'🗑️generated'
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='compressed-proof-',dir=generated) as folder:
    path=Path(folder)
    for mode in ('small','large'):
        body=proof.expected(mode)
        source=path/(mode+'.pdf')
        with fitz.open() as doc:
            doc.new_page()
            doc.embfile_add('sample.bin',body,filename='sample.bin')
            doc.save(source,deflate=True)
        download=path/(mode+'.bin')
        download.write_bytes(body)
        result=proof.run('download',[str(source),str(download),mode])
        assert result['download']['sha256']==result['source']['sha256']
        proof.run('inspect',[str(source),str(source),mode])
        download.write_bytes(body[:-1])
        try: proof.run('download',[str(source),str(download),mode])
        except ValueError: pass
        else: raise AssertionError('truncated download accepted')
    with fitz.open() as doc:
        doc.new_page().insert_text((20,30),'prior page one')
        doc.new_page().insert_text((20,30),'prior page two')
        prior=path/'prior.pdf'
        doc.save(prior)
    proof.run('previous',[str(prior),str(prior)])
    try: proof.run('previous',[str(prior),str(source)])
    except ValueError: pass
    else: raise AssertionError('wrong prior document accepted')
    import json
    evidence = path/'evidence'
    fixtures = evidence/'compressed-attachment-fixtures'
    fixtures.mkdir(parents=True)
    for mode in ('small','large'):
        (fixtures/(mode+'.pdf')).write_bytes((path/(mode+'.pdf')).read_bytes())
    rows = []
    for locale in ('en','de'):
        for mode in ('small','large','cancel'):
            detail = {'phase':'complete','error':''}
            if mode == 'cancel':
                saved = evidence/f'{locale}-compressed-cancel-previous.pdf'
                saved.write_bytes(prior.read_bytes())
                text = 'Opening “large.pdf” was cancelled; nothing was opened.' if locale == 'en' else 'Das Öffnen von „large.pdf“ wurde abgebrochen; es wurde nichts geöffnet.'
                detail.update(notice={'role':'status','text':text},previous=proof.run('previous',[str(prior),str(saved)]))
            else:
                src = fixtures/(mode+'.pdf')
                out = evidence/f'{locale}-compressed-{mode}.bin'
                out.write_bytes(proof.expected(mode))
                saved = evidence/f'{locale}-compressed-{mode}-saved.pdf'
                saved.write_bytes(src.read_bytes())
                detail.update(notice='shell.documentTransfer.file-opened|fixture',download=proof.run('download',[str(src),str(out),mode]),saved=proof.run('inspect',[str(src),str(saved),mode]))
            rows.append({'step':f'{locale}: compressed attachment {mode}','pass':True,'evidence':detail})
            rows.append({'step':f'{locale} compressed attachment {mode}: no console errors beyond known noise','pass':True})
    (evidence/'journey.json').write_text(json.dumps(rows))
    assert len(proof.run('reconcile',[str(evidence),str(prior)])['reports']) == 6
    (evidence/'en-compressed-small.bin').write_bytes(b'wrong')
    try: proof.run('reconcile',[str(evidence),str(prior)])
    except ValueError: pass
    else: raise AssertionError('reconciliation accepted altered download')
print('two compressed payload cohorts and wrong-byte/document controls passed')
