#!/usr/bin/env python3
"""🔁️ Brings the gateway and shell files listed in sync-list.txt into the build copy; run it only while this turn holds the build slot.
`--check` writes nothing and lists what it would take."""
import os, sys
os.chdir('/Users/ueli/Documents/semio')
COPY = '.cache/native-mcp/src/'
MODULES = '🧰️framework/🛍️products/💻️os/🔨️modules'
TICKET = os.path.dirname(os.path.abspath(__file__))
KEEPS_OTHER_LINE = '🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs'
CHECK = sys.argv[1:] == ['--check']
JOBS = '🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/'
def without_jobs(text):
    """The live view session with the hand-back hunks undone."""
    for new, old in (
        ('''            if self.spawned_jobs.is_empty() {
                scope.checkpoint()?;
                if std::time::Instant::now() >= deadline {
                    return Err(Self::budget_fault("the view session's deferred work did not settle within"));
                }
            }''', '''            scope.checkpoint()?;
            if std::time::Instant::now() >= deadline {
                return Err(Self::budget_fault("the view session's deferred work did not settle within"));
            }'''),
        ('''            let job_scope = self.owe_spawned_jobs(instance, &mut owed, scope)?;
''', '''            let spawned = !self.spawned_jobs.is_empty();
            owed.extend(self.run_spawned_jobs(instance, scope)?);
'''),
        ('job_scope.as_ref().unwrap_or(scope), |channel, turn| {', 'scope, |channel, turn| {'),
        ('''                    channel.capture_job_refusal(instance, effect);
''', ''),
        ('''            self.settle_spawned_jobs(&owed, idle && admitted)?;
            if idle && admitted && owed.is_empty() && invocations.is_empty() && self.spawned_jobs.is_empty() {''', '''            if idle && admitted && owed.is_empty() && invocations.is_empty() && !spawned && self.spawned_jobs.is_empty() {'''),
    ):
        assert text.count(new) == 1, ('view-session', new[:80])
        text = text.replace(new, old)
    return text
assert CHECK or not sys.argv[1:], 'usage: sync-mcp.py [--check]'
synced = 0
# only the files listed there go along: other machines keep publishing halves of their own changes into the live tree
for name in open(os.path.join(TICKET, 'sync-list.txt'), encoding='utf8').read().split():
    live = os.path.join(MODULES, name)
    data = open(live, 'rb').read()
    if name == KEEPS_OTHER_LINE:
        line = b'        references: None,\n'
        if line not in open(COPY + live, 'rb').read():
            assert data.count(line) == 1, 'the other worker\'s line moved'
            data = data.replace(line, b'')
    if name == '🌉️mcp/🏠️workspace/🧊️compiled-components/🦀️.rs' and b'fn shared_compiled_component' not in open(COPY + live, 'rb').read():
        # the copy defines that function in its artifact channel
        start = data.index(b'/// \xf0\x9f\xa7\xa9\xef\xb8\x8f The compiled code of the held component')
        data = data[:start] + data[data.index(b'\n}\n', start) + 4:]
    if not os.path.exists(os.path.join(TICKET, 'jobs-landed')):
        # the handed-back jobs reach the copy only through jobs-check.sh, once they compile
        if name in (JOBS + '💼️spawned-jobs/🦀️.rs', JOBS + '🧱️channel-record/🦀️.rs', JOBS + '🧩️instances/🦀️.rs'):
            continue
        if name == JOBS + '🎥️view-session/🦀️.rs':
            data = without_jobs(data.decode('utf8')).encode('utf8')
    if os.path.exists(COPY + live) and open(COPY + live, 'rb').read() == data:
        continue
    if not CHECK:
        os.makedirs(os.path.dirname(COPY + live), exist_ok=True)
        open(COPY + live, 'wb').write(data)
    synced += 1
    print('would sync' if CHECK else 'synced', name)
print(synced, 'files would be synced' if CHECK else 'files synced')
