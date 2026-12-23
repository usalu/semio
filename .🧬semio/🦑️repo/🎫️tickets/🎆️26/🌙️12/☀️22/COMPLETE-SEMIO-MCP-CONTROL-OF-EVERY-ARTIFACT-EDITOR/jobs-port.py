#!/usr/bin/env python3
"""💼️ Brings the handed-back spawned jobs (`Event::RunJob`) into the build copy: the files other machines' unpublished
work keeps from being synced whole get the same hunks as the live tree, the others are copied. Run it only while this turn
holds the build slot; usable more than once. jobs-check.sh is the only caller until `jobs-landed` exists."""
import os, shutil, sys
os.chdir('/Users/ueli/Documents/semio')
COPY = '.cache/native-mcp/src/'
F = '🧰️framework/'
P = F + '🛍️products/💻️os/🔨️modules/🔌️plugin/'
M = F + '🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/'
R = P + '⚛️reactor/🔄️turn/'
CHECK = sys.argv[1:] == ['--check']

def cut(text, start, end):
    begin = text.index(start)
    return text[begin:text.index(end, begin) + len(end)]

def take(path, hunks):
    """Each hunk is (old, new) or (start, end, new): the live text between two anchors, anchors included."""
    live = open(path, encoding='utf8').read()
    text = open(COPY + path, encoding='utf8').read()
    before = text
    for hunk in hunks:
        if len(hunk) == 2:
            old, new = hunk
        else:
            old, new = cut(text, hunk[0], hunk[1]), cut(live, hunk[0] if hunk[0] in live else hunk[2], hunk[1])
        if new in text:
            continue
        assert text.count(old) == 1, (path, old[:80], text.count(old))
        text = text.replace(old, new)
    if text != before:
        print('ported', path)
        if not CHECK:
            open(COPY + path, 'w', encoding='utf8').write(text)

def whole(path):
    if not os.path.exists(COPY + path) or open(path, 'rb').read() != open(COPY + path, 'rb').read():
        print('copied', path)
        if not CHECK:
            os.makedirs(os.path.dirname(COPY + path), exist_ok=True)
            shutil.copyfile(path, COPY + path)

def block(path, start, end):
    """The live text from `start` through `end`."""
    return cut(open(path, encoding='utf8').read(), start, end)

whole(M + '💼️spawned-jobs/🦀️.rs')
whole(M + '🧱️channel-record/🦀️.rs')
whole(M + '🎥️view-session/🦀️.rs')
whole(M + '🧩️instances/🦀️.rs')
for name in ('🦀️.rs', '🧪️tests/🦀️.rs', '🧪️tests/🟦️.ts', '🧪️tests/🧫️fixtures/🔣️.json', '🧪️tests/🧬️schema/🔣️.json'):
    whole(R + '🧵️spawned-jobs/' + name)

take(M + '📂️documents-and-backbone/🦀️.rs', [('spawned_jobs: std::collections::VecDeque::new(),', 'spawned_jobs: Default::default(),')])

X = M + '🔁️exchange-turns/🦀️.rs'
take(X, [
    ('''        let mut settling = false;
        while matches!(response, PendingResponsePage::Empty) || settling || !self.spawned_jobs.is_empty() ||''', '''        while matches!(response, PendingResponsePage::Empty) || !self.spawned_jobs.is_empty() ||'''),
    ('''            let outcome = self.with_native_turn_scoped_disposition(instance, &next_events[..1], scope, |channel, turn| {
                for effect in &turn.effects {
                    channel.note_deferred(effect);
''', '''            let job_scope = self.owe_spawned_jobs(instance, &mut next_events, scope)?;
            let outcome = self.with_native_turn_scoped_disposition(instance, &next_events[..1], job_scope.as_ref().unwrap_or(scope), |channel, turn| {
                for effect in &turn.effects {
                    channel.note_deferred(effect);
                    channel.capture_job_refusal(instance, effect);
'''),
])
text = open(COPY + X, encoding='utf8').read()
if 'run_spawned_jobs' in text:
    old = cut(text, '            if !self.spawned_jobs.is_empty() {\n                let completed', '                settling = false;\n            }\n')
    take(X, [(old, block(X, '            if !self.spawned_jobs.is_empty() {\n                self.settle', 'continue; }\n            }\n'))])

E = M + '🔀️extension-router/🦀️.rs'
take(E, [
    ('''            scope.advance(ActivationPhase::ReadingDocument, round as f64 / (round as f64 + 64.0))?;
            if std::time::Instant::now() >= deadline {''', '''            if self.spawned_jobs.is_empty() { scope.advance(ActivationPhase::ReadingDocument, round as f64 / (round as f64 + 64.0))?; }
            if self.spawned_jobs.is_empty() && std::time::Instant::now() >= deadline {'''),
    ('''            let answered = !invocations.is_empty() || !hops.is_empty() || !self.spawned_jobs.is_empty();
            owed.extend(self.settle_invocations(instance, &invocations, scope)?);
            owed.extend(self.run_spawned_jobs(instance, scope)?);''', '''            let answered = !invocations.is_empty() || !hops.is_empty();
            owed.extend(self.settle_invocations(instance, &invocations, scope)?);'''),
    ('''            if owed.is_empty() { owed.push(Event::Wake); }
            let (idle, admitted) = self.with_native_turn_scoped_disposition(instance, &owed[..1], scope, |channel, turn| {
                for effect in &turn.effects { channel.note_deferred(effect); }''', '''            let job_scope = self.owe_spawned_jobs(instance, &mut owed, scope)?;
            if owed.is_empty() { owed.push(Event::Wake); }
            let (idle, admitted) = self.with_native_turn_scoped_disposition(instance, &owed[..1], job_scope.as_ref().unwrap_or(scope), |channel, turn| {
                for effect in &turn.effects {
                    channel.note_deferred(effect);
                    channel.capture_job_refusal(instance, effect);
                }'''),
    ('''            if admitted { owed.remove(0); }
            if idle && admitted && owed.is_empty() && !answered && self.deferred_effects.is_empty() { return Ok(()); }''', '''            if admitted { owed.remove(0); }
            self.settle_spawned_jobs(&owed, idle && admitted)?;
            if idle && admitted && owed.is_empty() && !answered && self.deferred_effects.is_empty() && self.spawned_jobs.is_empty() { return Ok(()); }'''),
])

for name in ('🔣️.json', '🧬️.json', '🟦️.ts'):
    whole(F + '🔨️modules/🎠️kernel/📥️events/🧪️tests/' + name)
K = F + '🔨️modules/🎠️kernel/🦀️.rs'
take(K, [('''    JobCompleted {
        job: u64,
        result: RequestOutcome,
    },
''', block(K, '    JobCompleted {\n        job: u64,\n        result: RequestOutcome,\n    },\n', '        input: Vec<u8>,\n    },\n'))])
W = P + '🧬️schema/📜️events.wit'
take(W, [('''    outcome: completion-result,
  }

  /// 📨️ Replaces''', block(W, '    outcome: completion-result,\n  }\n  /// 🧵️', '  /// 📨️ Replaces')),
         ('    job-completed(job-completed-event),\n', '    job-completed(job-completed-event),\n    run-job(run-job-event),\n')])
def before(path, anchor, start):
    """Inserts the live line starting with `start` in front of the copy's `anchor`."""
    line = next(line for line in open(path, encoding='utf8').read().split('\n') if start in line) + '\n'
    take(path, [(anchor, line + anchor)])
def after(path, anchor, start):
    line = next(line for line in open(path, encoding='utf8').read().split('\n') if start in line) + '\n'
    take(path, [(anchor, anchor + line)])
before(P + '⚛️reactor/🧬️wit-bridge/🎟️event-lift/🦀️.rs', '        "message" => ev::Event::Message(', '"run-job" =>')
B = P + '⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs'
after(B, '            wit::Event::JobCompleted(completed) => completion_bytes(&completed.outcome),\n', 'wit::Event::RunJob(')
after(B, '        W::JobCompleted(payload) => Event::JobCompleted { job: payload.job, result: wit_completion_to_kernel(payload.outcome) },\n', 'W::RunJob(')
before(P + '🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs', '        Event::Message { source, payload } => wit_events::Event::Message(', 'Event::RunJob {')
before(P + '🖥️host/🧬️component-codec/🎟️retained-turn/🦀️.rs', '  W::Message(message)=>serde_json::json!(', 'W::RunJob(run)')
V = P + '🖥️host/🔁️poll/📥️events/🦀️.rs'
take(V, [('Event::StagedFormRequested{..}=>"stagedFormRequested"', 'Event::StagedFormRequested{..}=>"stagedFormRequested",Event::RunJob{..}=>"runJob"'),
         ('Event::JobCompleted{job,result}=>fields!(index;"job"=>uint(*job),"result"=>Self::Outcome(result)),\n', 'Event::JobCompleted{job,result}=>fields!(index;"job"=>uint(*job),"result"=>Self::Outcome(result)),Event::RunJob{job,kind,input}=>fields!(index;"job"=>uint(*job),"kind"=>Self::Text(kind),"input"=>Self::Bytes(input)),\n')])
take(P + '⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs', [('Event::JobCompleted(_)=>"job-completed",', 'Event::JobCompleted(_)=>"job-completed",Event::RunJob(_)=>"run-job",')])
D = R + '📨️event-dispatch/🦀️.rs'
take(D, [('            Event::JobCompleted { job, result } => job_completed_event(runtime, job, result, dirty, document_backbone_effects, identity, cx).await?,\n', block(D, '            Event::JobCompleted { job, result } => {', '                    job_completed_event(runtime, job, refusal, dirty, document_backbone_effects, identity, cx).await?;\n                }\n            }\n')),
         ('\nasync fn job_completed_event<PA', '\npub(super) async fn job_completed_event<PA')])
take(R + '🦀️.rs', [('use event_dispatch::*;\n', 'use event_dispatch::*;\n#[path = "🧵️spawned-jobs/🦀️.rs"]\nmod spawned_jobs;\nuse spawned_jobs::*;\n')])
K2 = R + '🌀️poll-kernel-turn/🦀️.rs'
take(K2, [('    let selected_event = if prior_port_retired && !folder_archive {', '    drive_spawned_jobs(runtime, SpawnedJobShare::Step, &mut dirty, &mut effects, identity, cx).await?;\n    let carries_command = command_page.is_some();\n    let selected_event = if prior_port_retired && !folder_archive {'),
          ('    advance_original_receiving(runtime, &mut dirty, &mut effects, identity, cx).await?;\n', block(K2, '    advance_original_receiving(runtime', 'drive_spawned_jobs(runtime, job_share, &mut dirty, &mut effects, identity, cx).await?;\n')),
          ('resumes_remain, document_load_work }, &effects)?;', 'resumes_remain, document_load_work, spawned_jobs_runnable: spawned_jobs_pending() }, &effects)?;')])
take(R + '🧯️retirement-drivers-and-turn-limits/🔦️more-work-sources/🦀️.rs', [
    ('    pub document_load: bool,\n}', '    pub document_load: bool,\n    /// 🧵️ A spawned job the host handed back still owes a turn.\n    pub spawned_jobs: bool,\n}'),
    ('        document_load: false,\n    };', '        document_load: false,\n        spawned_jobs: false,\n    };'),
    ('            (self.document_load, "document_load"),\n', '            (self.document_load, "document_load"),\n            (self.spawned_jobs, "spawned_jobs"),\n')])
take(R + '🔦️more-work-sources-and-tracing/🦀️.rs', [
    ('    pub(super) document_load_work: bool,\n}', '    pub(super) document_load_work: bool,\n    pub(super) spawned_jobs_runnable: bool,\n}'),
    ('resumes_remain, document_load_work } = inputs;', 'resumes_remain, document_load_work, spawned_jobs_runnable } = inputs;'),
    ('|| ui_retirement_work || document_load_work;', '|| ui_retirement_work || document_load_work || spawned_jobs_runnable;'),
    ('        document_load: document_load_work,\n    });', '        document_load: document_load_work,\n        spawned_jobs: spawned_jobs_runnable,\n    });')])
C = R + '📦️packages/🦀️rust/Cargo.toml'
before(C, 'semio-plugin-reactor-receiving-completed =', 'semio-plugin-reactor-jobs =')
after(C, '[dev-dependencies]\n', 'semio-plugin-testing-laws =')
J = P + '🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs'
take(J, [('    /// Answers `false` for a job this app never admitted.\n    pub fn admit_framework_reserved_commit(&mut self, history: &mut CommandHistory<A>, job: u64,', block(J, '    /// Answers `false` for a job this app never admitted.', 'pub fn admit_framework_reserved_commit(&mut self, history: &mut CommandHistory<A>, content_revision: &[u8], job: u64,')),
         ('        if self.reserved_commits.len() >= ARTIFACT_LIVE_OUTPUT_SLOTS {\n', block(J, '        if content_revision.get(..8)', '        if self.reserved_commits.len() >= ARTIFACT_LIVE_OUTPUT_SLOTS {\n'))])
I = P + '🧵️instance/🔌️plugin-app-impl/🦀️.rs'
take(I, [('admit_framework_reserved_commit(&mut app.history, job, output)?', 'admit_framework_reserved_commit(&mut app.history, &app.stores.store.content_revision_now(), job, output)?'),
         ('self.pending.admit_framework_reserved_commit(&mut self.history, job, output)\n', 'self.pending.admit_framework_reserved_commit(&mut self.history, &self.stores.store.content_revision_now(), job, output)\n')])
O = P + '⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs'
text = open(COPY + O, encoding='utf8').read()
new = block(O, '        Err(fault) => {\n            let mut frames', '            Ok(refused)\n        }\n')
if new not in text:
    function = cut(text, 'pub async fn plugin_complete_reserved_spawned_job', '\n}\n')
    old = '        Err(fault) => Err(fault.into()),\n'
    assert function.count(old) == 1
    take(O, [(function, function.replace(old, new))])
