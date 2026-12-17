from pathlib import Path
import difflib, io, json, tarfile

sources = [
 ('1796954840833-000067-g1-server','🧬️mutations/🦀️.rs'),
 ('1796968965424-000007-g1-m06','📝️text/🧬️mutations/🦀️.rs'),
 ('1796968965424-000015-g1-m06','💾️binary/🧬️mutations/🦀️.rs'),
 ('1796968965424-000013-g1-m06','📡️.protocol.semio'),
]
changes = {}
for lost, pattern in sources:
    oldpath = next(Path('.cache/f/lost', lost).rglob(pattern))
    path = Path(str(oldpath).split(lost + '/', 1)[1])
    data = path.read_bytes(); stamp = path.stat().st_mtime_ns
    current = data.decode().splitlines(keepends=True)
    prior = oldpath.read_text().splitlines(keepends=True)
    edits = []
    for op, i, j, k, l in difflib.SequenceMatcher(None,current,prior,autojunk=False).get_opcodes():
        if op != 'insert': continue
        added = ''.join(prior[k:l])
        if 'macro_rules! evidence_mutation' in added:
            added = added[added.index('macro_rules! evidence_mutation'):]
        elif 'record change-envelope-pressure-test tag=64' in added:
            added = '\n' + added[added.index('record change-envelope-pressure-test tag=64'):]
        elif not any(x in added for x in ('ChangeEnvelopePressureTest','TAG_CHANGE_ENVELOPE_PRESSURE_TEST','change-envelope-pressure-test')):
            continue
        if 'change-zone-ventilation-effectiveness' in added or 'ChangeZoneVentilationEffectiveness' in added:
            continue
        if '#[cfg(test)]' in added or 'value:None' in added: continue
        edits.append((i,added))
    assert len(edits) == {'🧬️mutations/🦀️.rs':3,'📝️text/🧬️mutations/🦀️.rs':2,'💾️binary/🧬️mutations/🦀️.rs':4,'📡️.protocol.semio':1}[pattern], (pattern,len(edits))
    for position, added in reversed(edits): current.insert(position,added)
    changes[path] = (data,stamp,''.join(current))
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup = Path('/Users/ueli/.cache/semio-norms-custody/din16798-mutation-pre-recovery-20261213T2054Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup, 'w:gz') as dest:
    for path, (data, _, _) in changes.items():
        info = tarfile.TarInfo(str(path)); info.size = len(data); info.mtime = path.stat().st_mtime
        dest.addfile(info, io.BytesIO(data))
assert all(p.read_bytes() == data and p.stat().st_mtime_ns == stamp for p,(data,stamp,_) in changes.items())
for path, (_,_,value) in changes.items(): path.write_text(value)
print('recovered pressure native mutation and codecs', backup)
