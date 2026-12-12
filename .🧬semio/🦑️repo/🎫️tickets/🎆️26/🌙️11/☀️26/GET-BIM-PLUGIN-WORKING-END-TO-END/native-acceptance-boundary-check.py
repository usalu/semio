from pathlib import Path
import contextlib, importlib.util, io, json, sqlite3, sys, tempfile
sys.dont_write_bytecode = True
root = Path(__file__).parent
spec = importlib.util.spec_from_file_location("extract", root / "native-acceptance-extract.py")
extract = importlib.util.module_from_spec(spec)
spec.loader.exec_module(extract)
fixture = json.loads((root / "native-acceptance-boundary-fixture.json").read_text())
page_events = json.loads((root / "native-scene-events.json").read_text())[0]["events"]
session = '[TRACE] wgpu-shell session example {"exampleId":"house"}\n'

def ingress(context):
    return f'[TRACE] ui-doc ingress window={context["window"]} generation={context["generation"]} nodes=1\n'

def evidence(context):
    frame = f'[TRACE] world3d surface={context["surface"]} draws=1 instances=1 passes=1 state-draws=1 state-instances=1 bridge=false apply=false apply-faulted=false rebuild=false fault=None meshes=[x:v3/i3] meshes=5b instances=5b lanes=[meshes:5,instances:5]\n'
    events = [dict(event, window=context["window"], generation=context["generation"]) for event in page_events]
    return frame * 2 + ''.join('[TRACE] ui-scene-resource ' + json.dumps(event) + '\n' for event in events)

def prelog(case):
    text = session
    for role in case["pre"]:
        text += ingress(fixture["contexts"][role])
        if role == "old" and text.count(ingress(fixture["contexts"]["old"])) == 1:
            text += evidence(fixture["contexts"]["old"])
        if role == "new":
            text += evidence(fixture["contexts"]["new"])
    return text

def postlog(case):
    text = ''
    for role in case["post"]:
        text += ingress(fixture["contexts"][role])
        if role == "new":
            text += evidence(fixture["contexts"]["new"])
    return text

generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
db = sqlite3.connect(":memory:")
db.execute('create table events (phase text, window text, generation integer)')
query = "select exists(select 1 from events where phase='before' and window=?1 and generation=?2) and exists(select 1 from events where phase='after' and window=?3 and generation=?4) and (?1<>?3 or ?2<>?4)"
with tempfile.TemporaryDirectory(dir=generated) as directory:
    log = Path(directory) / 'desktop.log'
    old = fixture["contexts"]["old"]
    for case in fixture["cases"]:
        new = fixture["contexts"][case["new"]]
        db.execute('delete from events')
        db.executemany('insert into events values (?,?,?)', [(phase, fixture["contexts"][name]["window"], fixture["contexts"][name]["generation"]) for phase, names in [('before',case['pre']),('after',case['post'])] for name in names])
        # Plan is never the operator-confirmed reopened World in this fixture.
        expected = bool(db.execute(query, (old['window'],old['generation'],new['window'],new['generation'])).fetchone()[0]) and case['new'] != 'plan' and 'new' in case['post']
        assert expected == case['expected'], case['id']
        log.write_text(prelog(case))
        receipt = extract.close_receipt(log, 0, old['window'], old['generation'], old['surface'])
        with log.open('a') as output:
            output.write(postlog(case))
            output.write('[TRACE] unfinished')
        if case['new'] == 'plan':
            # A caller must explicitly identify World; Plan has no World census or page proof here.
            result = extract.verify(log, receipt, new['window'], new['generation'], new['surface'])
            actual = result['automaticChecksPass']
        else:
            try:
                result = extract.verify(log, receipt, new['window'], new['generation'], new['surface'])
                actual = result['automaticChecksPass']
                if actual:
                    assert result['reopened']['ingressByte'] >= receipt['closeByte']
                    assert result['initial']['ingressByte'] < receipt['closeByte']
                    assert result['initial']['surface'] != result['reopened']['surface']
                    assert result['nativeEndToEndPass'] is False
            except ValueError:
                actual = False
        assert actual == expected, (case['id'], actual)
    log.write_text(session + ingress(old) + evidence(old))
    receipt_path = Path(directory) / 'close.json'
    original_argv = sys.argv
    try:
        sys.argv = ['native-acceptance-extract.py','mark-close',str(log),'--receipt',str(receipt_path),'--session-byte','0','--initial-window',old['window'],'--initial-generation',str(old['generation']),'--initial-surface',old['surface'],'--confirmed-closed']
        with contextlib.redirect_stdout(io.StringIO()): assert extract.main() == 0
        with log.open('a') as output: output.write(ingress(fixture['contexts']['new']) + evidence(fixture['contexts']['new']))
        new = fixture['contexts']['new']
        sys.argv = ['native-acceptance-extract.py','verify',str(log),'--receipt',str(receipt_path),'--reopened-window',new['window'],'--reopened-generation',str(new['generation']),'--reopened-surface',new['surface']]
        capture=io.StringIO()
        with contextlib.redirect_stdout(capture): assert extract.main() == 0
        assert json.loads(capture.getvalue())['nativeEndToEndPass'] is False
    finally:
        sys.argv = original_argv
    log.write_text(session + ingress(old) + evidence(old) + '[TRACE] partial')
    try:
        extract.close_receipt(log,0,old['window'],old['generation'],old['surface'])
        raise AssertionError('partial line was accepted')
    except ValueError as error:
        assert 'partial' in str(error)
    log.write_text(session + ingress(old) + evidence(old))
    receipt=extract.close_receipt(log,0,old['window'],old['generation'],old['surface'])
    with log.open('a') as output: output.write(ingress(fixture['contexts']['new']) + evidence(fixture['contexts']['new']))
    content=log.read_bytes();log.write_bytes(content.replace(b'exampleId',b'exampleID',1))
    try:
        extract.verify(log,receipt,'world-b',1,'surface-b')
        raise AssertionError('rewritten prefix was accepted')
    except ValueError as error:
        assert 'prefix' in str(error)
    log.write_text(session + ingress(old) + evidence(old))
    receipt=extract.close_receipt(log,0,old['window'],old['generation'],old['surface'])
    with log.open('a') as output: output.write(ingress(fixture['contexts']['new']) + evidence(fixture['contexts']['new']))
    log.rename(log.with_name('old.log'))
    log.write_text(session + ingress(old) + evidence(old) + ingress(fixture['contexts']['new']) + evidence(fixture['contexts']['new']))
    try:
        extract.verify(log,receipt,'world-b',1,'surface-b')
        raise AssertionError('replacement was accepted')
    except ValueError as error:
        assert 'identity' in str(error)
db.close()
print(json.dumps({'cases':len(fixture['cases']),'oracle':'sqlite','census':'native-family-census.py','partialClose':'rejected','changedPrefix':'rejected','replacedLog':'rejected','cli':'pass'}))
