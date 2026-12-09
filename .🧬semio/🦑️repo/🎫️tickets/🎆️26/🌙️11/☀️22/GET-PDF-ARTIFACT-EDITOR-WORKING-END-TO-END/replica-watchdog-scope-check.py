from pathlib import Path
p = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs')
s = p.read_text()
run, turns = s.split('fn turns(', 1)
assert '&phase, cancelled, emit)' in run
assert 'finished.store(true, Ordering::Relaxed);' in run
assert 'phase: &Arc<Phase>' in turns.split('-> Result<(), String>', 1)[0]
assert 'finished.store(' not in turns.split('#[cfg(test)]', 1)[0]
