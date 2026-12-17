from pathlib import Path
import io, json, tarfile

base=Path('.cache/f/lost')
oldroot=next((base/'1797049975271-000000-g1-server').rglob('✏️editor/🦀️.rs'))
oldcmd=next((base/'1796918138001-000035-g1-server').rglob('✏️editor/🎮️commands/✏️set-field/🦀️.rs'))
def live(p): return Path(str(p).split('g1-server/',1)[1])
root,cmd=map(live,(oldroot,oldcmd))
before={p:p.read_bytes() for p in (root,cmd)}; stamps={p:p.stat().st_mtime_ns for p in before}
s=before[root].decode(); previous=oldroot.read_text()
declarations='#[path = "airflow-evidence-draft.rs"]\nmod airflow_evidence_draft;\n#[path = "steady-pressure-draft.rs"]\nmod steady_pressure_draft;\n\n'
anchor='//#region 🪄️LiveRender'
assert s.count(anchor)==1 and declarations not in s
s=s.replace(anchor,declarations+anchor)
start=previous.index('                (None, Ok(revision)) if selection.entities.is_empty()')
end=previous.index('\n                ',start+20)
block=previous[start:previous.index('\n                }),',start)+len('\n                }),')]+'\n'
anchor='                _ => properties,'
assert s.count(anchor)==1
s=s.replace(anchor,block+anchor)
c=before[cmd].decode(); old=oldcmd.read_text()
anchor='    semio_s_plugin_norm_app_surface::dispatch_set_field(doc.snapshot, &payload.path, &payload.value_json, |document, edit| semio_s_artifact_norm_din16798_mutations::resolve_edit(document, edit))'
assert c.count(anchor)==1
start=old.index('    let (path, value) = match payload.path.as_str()'); end=old.index('\n}',start)
c=c.replace(anchor,old[start:end])
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-editor-pre-recovery-20261213T2056Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
root.write_text(s);cmd.write_text(c)
print('restored pressure editor routes',backup)
