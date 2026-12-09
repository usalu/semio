from pathlib import Path

path = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs')
source = path.read_text()
attempt = source.split('fn attempt(', 1)[1].split('pub(in super::super) fn drive(', 1)[0]
body = attempt.split('let body = ||', 1)[1].split('let Some(held) = held', 1)[0]
assert 'shards::retry_when_full(' in body, 'retry and collection must run inside held lane body'
assert 'collect(&store.join("u"), shards::critical_host_free_bytes(), context.stop)' in body, 'reclaim target must use bounded host policy'
assert '|| held.release(retire.get()), body' in attempt, 'lane must remain held for the retry body'
assert 'u64::MAX, context.stop' not in source, 'retry must not request unlimited reclamation'
print('Cargo retry scope and bounded target verified')
