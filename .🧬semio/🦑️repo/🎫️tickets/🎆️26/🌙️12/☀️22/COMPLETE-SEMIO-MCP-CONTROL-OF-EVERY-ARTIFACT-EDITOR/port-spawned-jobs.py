#!/usr/bin/env python3
"""💼️ Ports the spawned-job host into the build copy's channel files, which other machines' unpublished work keeps from being synced whole; run it only while this turn holds the build slot. Usable more than once. Once `jobs-landed` exists the copy holds the newer hand-back of jobs-port.py and nothing is left to port."""
import os, sys
os.chdir('/Users/ueli/Documents/semio')
if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'jobs-landed')):
    sys.exit(0)
B = '.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/'
def edit(name, mark, pairs):
    text = open(B + name, encoding='utf8').read()
    if mark in text:
        return
    for old, new in pairs:
        assert text.count(old) == 1, (name, old)
        text = text.replace(old, new)
    open(B + name, 'w', encoding='utf8').write(text)
    print('ported', name or '🦀️.rs')
edit('🦀️.rs', 'mod spawned_jobs;', [('''#[path = "📏️document-load-report/🦀️.rs"]
mod document_load_report;''', '''#[path = "📏️document-load-report/🦀️.rs"]
mod document_load_report;

#[cfg(not(target_arch = "wasm32"))]
#[path = "💼️spawned-jobs/🦀️.rs"]
mod spawned_jobs;''')])
edit('🔀️extension-router/🦀️.rs', 'self.note_jobs(effect);', [('''    pub(super) fn note_deferred(&mut self, effect: &Effect) {
        self.unapplied_load''', '''    pub(super) fn note_deferred(&mut self, effect: &Effect) {
        self.note_jobs(effect);
        self.unapplied_load'''), ('''            let answered = !invocations.is_empty() || !hops.is_empty();
            owed.extend(self.settle_invocations(instance, &invocations, scope)?);''', '''            let answered = !invocations.is_empty() || !hops.is_empty() || !self.spawned_jobs.is_empty();
            owed.extend(self.settle_invocations(instance, &invocations, scope)?);
            owed.extend(self.run_spawned_jobs(instance, scope)?);''')])
edit('📂️documents-and-backbone/🦀️.rs', 'spawned_jobs:', [('            deferred_effects: Vec::new(),', '''            deferred_effects: Vec::new(),
            spawned_jobs: std::collections::VecDeque::new(),''')])
edit('🔁️exchange-turns/🦀️.rs', 'run_spawned_jobs', [('''        let deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        let mut foreign: Vec<u64> = Vec::new();
        let mut next_events = vec![semio_framework::kernel::Event::Wake];
        while matches!(response, PendingResponsePage::Empty) || next_events''', '''        let mut deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        let mut foreign: Vec<u64> = Vec::new();
        let mut next_events = vec![semio_framework::kernel::Event::Wake];
        let mut settling = false;
        while matches!(response, PendingResponsePage::Empty) || settling || !self.spawned_jobs.is_empty() || next_events'''), ('''                next_events.extend(completed);
                idle = false;
            }
            if matches!(response, PendingResponsePage::Empty) && idle && admitted {''', '''                next_events.extend(completed);
                idle = false;
            }
            if !self.spawned_jobs.is_empty() {
                let completed = self.run_spawned_jobs(instance, scope)?;
                if next_events.len() == 1 && matches!(next_events[0], semio_framework::kernel::Event::Wake) { next_events.clear(); }
                next_events.extend(completed);
                deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
                settling = true;
                idle = false;
            } else if idle && admitted {
                settling = false;
            }
            if matches!(response, PendingResponsePage::Empty) && idle && admitted {''')])
edit('📂️documents-and-backbone/🦀️.rs', 'if let Err(fault) = loaded {', [('''        match archive {
            Some(bytes) => {
                let carrier = checked_archive_carrier(bytes, pack, spr)?;
                self.load_archive_carrier(instance, carrier, scope)?;
            }
            None => self.load_document_archive(instance, pack, spr, scope)?,
        }
        self.session_documents.insert(instance, artifact_id.to_string());''', '''        let loaded = match archive {
            Some(bytes) => checked_archive_carrier(bytes, pack, spr).and_then(|carrier| self.load_archive_carrier(instance, carrier, scope)),
            None => self.load_document_archive(instance, pack, spr, scope),
        };
        if let Err(fault) = loaded {
            self.discard_instance(instance);
            return Err(fault);
        }
        self.session_documents.insert(instance, artifact_id.to_string());''')])
