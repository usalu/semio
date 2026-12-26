"""✂️ Takes the per-command currency renewal out of the gateway's exchange turns in the build copy: the guest refuses a renewed physical
source authority ("original actor context renewed its physical source authority"), so no large input was admitted. The escrow trace
stays. Live keeps the call until the host's succession correction replaces it. python3 no-renew-apply.py [--revert] [--live]"""
import pathlib, sys

root = pathlib.Path(__file__).resolve().parents[7]
base = root if '--live' in sys.argv else root / '.cache/native-mcp/src'
path = base / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs'
call = '                guest.renew_command_currencies().map_err(|error| Self::not_wired("command currencies", format!("{error:?}")))?;'
before = '                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() {\n                    eprintln!("[semio-os-mcp] escrow instance'
text = path.read_text(encoding='utf-8')
if '--revert' in sys.argv:
    if call not in text:
        assert text.count(before) == 1, 'anchor'
        path.write_text(text.replace(before, call + '\n' + before), encoding='utf-8')
    print('call is in', path.relative_to(root))
else:
    path.write_text(text.replace(call + '\n', ''), encoding='utf-8')
    print('call is out of', path.relative_to(root))
