"""🪧️ A held document is never loaded again silently: the gateway says which document, what differs between the pair the guest was seeded
with and the stored one, and whether the hub asked for it. Live and copy; rerunnable."""
import pathlib

root = pathlib.Path(__file__).resolve().parents[7]
name = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs'
anchor = '''        if changed || inbound.as_ref().is_some_and(|delivery| delivery.reseeded) {
            channel.reseed_session_document(instance);'''
added = '''        if changed || inbound.as_ref().is_some_and(|delivery| delivery.reseeded) {
            if let Some((pair, held)) = self.seeded.lock().expect("seeded document lock poisoned").get(&instance) {
                eprintln!("[semio-os-mcp] reload instance={instance} document={artifact_id} pack={}->{} differs={} spr={}->{} differs={} archive={:?}->{:?} hub={}", pair.pack.len(), document.pack.len(), pair.pack != document.pack, pair.spr.len(), document.spr.len(), pair.spr != document.spr, held.as_ref().map(|bytes| bytes.len()), archive.as_ref().map(|bytes| bytes.len()), inbound.as_ref().is_some_and(|delivery| delivery.reseeded));
            }
            channel.reseed_session_document(instance);'''
for base in (root, root / '.cache/native-mcp/src'):
    path = base / name
    text = path.read_text(encoding='utf-8')
    if '[semio-os-mcp] reload instance=' not in text:
        assert text.count(anchor) == 1, (str(base), text.count(anchor))
        path.write_text(text.replace(anchor, added), encoding='utf-8')
    print('reload trace in', 'copy' if 'native-mcp' in str(base) else 'live')
