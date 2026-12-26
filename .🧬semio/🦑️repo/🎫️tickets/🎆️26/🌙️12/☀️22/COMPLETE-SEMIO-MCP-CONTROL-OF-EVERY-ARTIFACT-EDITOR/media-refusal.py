#!/usr/bin/env python3
"""📤️ MediaOut lends the encoder its construction recipient: without it every declared output port except artifact:out failed with
"native encoder requires its original construction recipient" before the export's own answer or reason existed; and a failure
while receiving never replaces the export's own refusal. media-refusal.py [--check] [<root>]; usable more than once."""
import os, sys
check = '--check' in sys.argv
root = next((a for a in sys.argv[1:] if not a.startswith('--')), '/Users/ueli/Documents/semio')
P = os.path.join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/')
texts = {}
def sub(path, old, new):
    s = texts.get(path) or open(P + path, encoding='utf8').read()
    if new not in s:
        assert s.count(old) == 1, (path, old[:90], s.count(old))
        s = s.replace(old, new)
    texts[path] = s
X = '⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs'
sub(X, 'let grant=cx.retained_grant();let artifact=identity.encode(|native|{let mut encoder=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);let result=::semio_framework_async::poll::resolve_ready(plugin_produce_media(runtime,instance_id,port,"",&mut encoder,cx));cx.consume_retained(encoder.progress()).map_err(semio_plugin_decl_app::MediaArtifactOperationFailure::from)?;result});',
    'let grant=cx.retained_grant();let(mut spent,mut received)=(Default::default(),Default::default());let mut recipient=semio_framework_job_receiving::OriginalJobConstructionRecipient::new(grant,Default::default(),&mut spent,&mut received);let artifact=semio_framework_value_native_owned::native_decoding::OriginalConstructionAuthority::new(semio_framework_job_receiving::OriginalJobConstructionDriver).with_loan(&mut recipient,|construction|identity.encode(|native|native.with_construction_recipient(construction,|native|{let mut encoder=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);let result=::semio_framework_async::poll::resolve_ready(plugin_produce_media(runtime,instance_id,port,"",&mut encoder,cx));cx.consume_retained(encoder.progress()).map_err(semio_plugin_decl_app::MediaArtifactOperationFailure::from)?;result})))?;')
C = '⚛️reactor/🏃️runtime/🔄️exchange/📦️packages/🦀️rust/Cargo.toml'
# path dependencies like their neighbours: the exchange crate inherits from the root workspace, which declares no
# job-receiving entry, and every workspace whose graph holds the crate would need its lock edges either way
RECEIVING = 'semio-framework-job-receiving = { path = "../../../../../../../../../🔨️modules/🧵️job/🛬️receiving/📦️packages/🦀️rust" }\n'
OWNED = 'semio-framework-value-native-owned = { path = "../../../../../../../../../🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust" }\n'
texts[C] = open(P + C, encoding='utf8').read().replace('semio-framework-job-receiving = { workspace = true }\n', RECEIVING).replace('semio-framework-value-native-owned = { workspace = true }\n', OWNED)
sub(C, 'semio-framework-job = { path = "../../../../../../../../../🔨️modules/🧵️job/📦️packages/🦀️rust" }\n',
    'semio-framework-job = { path = "../../../../../../../../../🔨️modules/🧵️job/📦️packages/🦀️rust" }\n' + RECEIVING + OWNED)
M = '🧵️instance/🪢️members/📥️staging/🎞️media-transfer/🦀️.rs'
sub(M, 'owner.receive_nested::<Media, Result<Option<MediaArtifact>,semio_plugin_decl_app::MediaArtifactOperationFailure>,', 'let received = owner.receive_nested::<Media, Result<Option<MediaArtifact>,semio_plugin_decl_app::MediaArtifactOperationFailure>,')
sub(M, '''            })().map(|value| { *result = Some(value); }).map_err(Into::into) })).result.map_err(|failure| failure.to_value_error())?;
            let exported = produced.ok_or_else(|| ValueError::invariant("media export produced no result"))??;
            return Ok(exported);''', '''            })().map(|value| { *result = Some(value); }).map_err(Into::into) })).result;
            // the export's own refusal is the answer whatever happens while it is received
            if let Some(Err(refusal)) = produced { return Err(refusal); }
            received.map_err(|failure| failure.to_value_error())?;
            let exported = produced.ok_or_else(|| ValueError::invariant("media export produced no result"))??;
            return Ok(exported);''')
for path, text in texts.items():
    if text != open(P + path, encoding='utf8').read():
        print('would write' if check else 'wrote', path)
        if not check:
            open(P + path, 'w', encoding='utf8').write(text)
# every lockfile that holds the crate gets the two new edges, in Cargo's sorted order
EDGES = ['semio-framework-job-receiving', 'semio-framework-value-native-owned']
for lock in ('Cargo.lock', '🌎️hub/Cargo.lock', 'aggregate/Cargo.lock', 'aggregate-without-bim/Cargo.lock', '🧰️framework/Cargo.lock'):
    path = os.path.join(root, lock)
    if not os.path.isfile(path):
        continue
    text = open(path, encoding='utf8').read()
    start = text.find('[[package]]\nname = "semio-plugin-runtime-exchange"\n')
    if start < 0:
        continue
    open_at = text.index('dependencies = [\n', start) + len('dependencies = [\n')
    close_at = text.index('\n]', open_at)
    rows = text[open_at:close_at].split('\n')
    missing = [f' "{edge}",' for edge in EDGES if f' "{edge}",' not in rows]
    if missing:
        rows = sorted(rows + missing, key=lambda row: row.strip(' ",'))
        print('would write' if check else 'wrote', lock)
        if not check:
            open(path, 'w', encoding='utf8').write(text[:open_at] + '\n'.join(rows) + text[close_at:])
