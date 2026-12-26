#!/usr/bin/env python3
"""🪟️ Gateway part of opening by the saved head (design B), 🌉️mcp only: python3 apply.py [--root <tree>] [--check]. Needs the store's
load window (load-window/apply.py) and window guest in that tree. Nothing is written unless every anchor fits; a second run writes nothing."""
import os, sys
here = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
root = args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio'
W = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/'
ROUTING = W + '🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs'
PORT = W + '🔀️dispatch/🔌️channel-port/🦀️.rs'
DISPATCH = W + '🔀️dispatch/🦀️.rs'
CARGO = W + '🪟️workspace-host/📦️packages/🦀️rust/Cargo.toml'
MODULE = W + '🏠️workspace/🪟️history-window/🦀️.rs'
TESTS = W + '🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs'
FILES = {'window.rs': MODULE, 'laws.rs': W + '🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🪟️history-window/🦀️.rs', 'history-window.json': W + '🏠️workspace/🧪️tests/🧫️fixtures/history-window.json'}
N = '#[cfg(not(target_arch = "wasm32"))]\n'
EDITS = []
def hunk(path, old, new): EDITS.append((path, old, new))

hunk(ROUTING, '/// 🚧️ The failed document loads of one gateway.\n', '/// 🪟️ Opening a folder document by its saved head.\n' + N + '#[path = "../🪟️history-window/🦀️.rs"]\npub mod history_window;\n\n/// 🚧️ The failed document loads of one gateway.\n')
hunk(ROUTING, '    selected: Mutex<HashMap<u32, (AppRoute, Option<String>)>>,\n', '''    /// 🪟️ The load window of every guest instance that was opened by its document's saved head.
    ''' + N + '''    windows: Mutex<HashMap<(AppRoute, u32), history_window::GuestWindow>>,
    /// 📝️ Heads passed over at a load, waiting to be kept as notices of their artifact.
    head_notes: Mutex<Vec<(String, String)>>,
    selected: Mutex<HashMap<u32, (AppRoute, Option<String>)>>,
''')
hunk(ROUTING, 'loads: Mutex::default(), default_apps:', 'loads: Mutex::default(), #[cfg(not(target_arch = "wasm32"))] windows: Mutex::default(), head_notes: Mutex::default(), default_apps:')
hunk(ROUTING, '    fn persist_folder_guest(&self, route: &AppRoute, instance: u32, artifact_id: &str, channel: &mut PluginArtifactChannel, may_drop_history: bool) -> Result<(), Fault> {\n', '''    /// 🪟️ The bytes `instance`'s guest is loaded with: the load window of a stored pair that has a current head, else `None` for the whole
    /// log, keeping a note when a head had to be passed over. Members load whole.
    fn open_by_head(&self, key: &(AppRoute, u32), artifact_id: &str, document: &SessionDocumentPair, archive: Option<&[u8]>) -> Result<Option<Vec<u8>>, Fault> {
        if self.folder.is_none() || self.hub.is_some() || archive.is_some_and(|bytes| PluginArtifactChannel::archive_has_owned_members(bytes, &document.pack, &document.spr).unwrap_or(true)) {
            return Ok(None);
        }
        #[cfg(feature = "testkit")]
        if self.heads.probe.whole_only.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(None);
        }
        match semio_framework_async::block_on(history_window::plan(&document.spr)) {
            history_window::LoadPlan::Window(held) => {
                #[cfg(feature = "testkit")]
                self.heads.probe.windows.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let spr = held.spr.clone();
                self.windows.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(key.clone(), held);
                Ok(Some(spr))
            }
            history_window::LoadPlan::Whole(note) => {
                if let Some(note) = note {
                    eprintln!("[semio-os-mcp] load document={artifact_id} {}", note.text());
                    self.head_notes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((artifact_id.to_string(), note.text().to_string()));
                }
                Ok(None)
            }
        }
    }

    fn windowed(&self, key: &(AppRoute, u32)) -> Option<history_window::GuestWindow> {
        self.windows.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(key).cloned()
    }

    /// 📖️ Loads the whole stored document in place of a windowed guest, reporting to and cancellable by `scope`. A load that fails
    /// leaves no guest; the next request opens by the head again.
    fn load_whole(&self, channel: &mut PluginArtifactChannel, route: &AppRoute, instance: u32, artifact_id: &str, scope: &ActivationScope) -> Result<(), Fault> {
        channel.reseed_session_document(instance);
        self.windows.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&(route.clone(), instance));
        let Some((_, document)) = self.session_document_for(instance, route) else { return Ok(()) };
        let archive = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).and_then(|binding| binding.archive.clone());
        #[cfg(feature = "testkit")]
        self.heads.probe.loads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        channel.load_session_document(instance, artifact_id, &document.pack, &document.spr, archive.as_deref().map(Vec::as_slice), scope)?;
        channel.ensure_document_backbone(instance, scope)?;
        self.seeded.lock().expect("seeded document lock poisoned").insert(instance, (document, archive));
        Ok(())
    }

    fn persist_folder_guest(&self, route: &AppRoute, instance: u32, artifact_id: &str, channel: &mut PluginArtifactChannel, may_drop_history: bool) -> Result<(), Fault> {
''')
hunk(ROUTING, '''        let since = match held.as_ref().filter(|_| !may_drop_history) {
            Some(held) => channel.read_history_since(instance, &held.spr)?.map(|spr| (held.pack.clone(), spr)),
            None => None,
        };
        let (pack, spr) = match since {''', '''        let key = (route.clone(), instance);
        let window = self.windowed(&key);
        let mut next_window = None;
        let since = match held.as_ref().filter(|_| !may_drop_history || window.is_some()) {
            Some(held) => match &window {
                Some(window) => {
                    let guest = channel.read_history_since(instance, &window.spr)?.ok_or_else(|| Fault { code: semio_os_mcp_port::channel_port::HISTORY_MISMATCH_FAULT_CODE.into(), message: "document.history-mismatch: the editor's history does not append to what it opened, so nothing was saved".into() })?;
                    let Some((spr, held_next)) = semio_framework_async::block_on(window.appended(&held.spr, guest))? else { return Ok(()) };
                    next_window = Some(held_next);
                    Some((held.pack.clone(), spr))
                }
                None => channel.read_history_since(instance, &held.spr)?.map(|spr| (held.pack.clone(), spr)),
            },
            None => None,
        };
        let (pack, spr) = match since {''')
hunk(ROUTING, '''        self.seeded.lock().expect("seeded document lock poisoned").insert(instance, (pair, binding.archive.clone()));
        Ok(())
    }''', '''        self.seeded.lock().expect("seeded document lock poisoned").insert(instance, (pair, binding.archive.clone()));
        if let Some(next_window) = next_window {
            self.windows.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(key, next_window);
        }
        Ok(())
    }''')
hunk(ROUTING, '''        let loaded = channel.load_session_document(instance, artifact_id, &document.pack, &document.spr, archive.as_deref().map(Vec::as_slice), scope)''', '''        let window_spr = match loading {
            true => {
                self.windows.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&key);
                self.open_by_head(&key, artifact_id, document, archive.as_deref().map(Vec::as_slice))?
            }
            false => None,
        };
        let (load_spr, load_archive) = match &window_spr {
            Some(spr) => (spr.as_slice(), None),
            None => (document.spr.as_slice(), archive.as_deref().map(Vec::as_slice)),
        };
        let loaded = channel.load_session_document(instance, artifact_id, &document.pack, load_spr, load_archive, scope)''')
hunk(ROUTING, '''        let frames = match seeded {
            Ok(()) => Box::pin(channel.exchange_scoped(instance, commands, scope)).await,
            Err(fault) => Err(fault),
        };''', '''        #[cfg(not(target_arch = "wasm32"))]
        let repeat = match (&seeded, session_artifact_id.as_deref(), self.windowed(&(route.clone(), instance))) {
            (Ok(()), Some(artifact_id), Some(_)) if replaces => {
                self.load_whole(channel, &route, instance, artifact_id, scope)?;
                None
            }
            (Ok(()), Some(_), Some(_)) => Some(commands.clone()),
            _ => None,
        };
        let frames = match seeded {
            Ok(()) => Box::pin(channel.exchange_scoped(instance, commands, scope)).await,
            Err(fault) => Err(fault),
        };
        #[cfg(not(target_arch = "wasm32"))]
        let frames = match (repeat, session_artifact_id.as_deref()) {
            (Some(commands), Some(artifact_id)) if history_window::refused_windowed(&frames) => match self.load_whole(channel, &route, instance, artifact_id, scope) {
                Ok(()) => Box::pin(channel.exchange_scoped(instance, commands, scope)).await,
                Err(fault) => Err(fault),
            },
            _ => frames,
        };''')
hunk(ROUTING, '''    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        let route = self.resolved_route(self.route_for(instance, &[])?, scope)?;''', '''    fn drain_head_notes(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut *self.head_notes.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }

    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        let route = self.resolved_route(self.route_for(instance, &[])?, scope)?;''')
hunk(PORT, '''    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault>;
}''', '''    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault>;

    /// 📝️ Saved heads this channel passed over since the last call, as (artifact, note).
    fn drain_head_notes(&mut self) -> Vec<(String, String)> {
        Vec::new()
    }
}''')
hunk(DISPATCH, '''    pub fn notices_of(&self, artifact_id: &str) -> Vec<serde_json::Value> {
        self.notices.lock().expect("notice log lock poisoned").of(artifact_id)''', '''    pub fn notices_of(&self, artifact_id: &str) -> Vec<serde_json::Value> {
        let passed_over = self.channel.lock().expect("artifact channel lock poisoned").drain_head_notes();
        let mut notices = self.notices.lock().expect("notice log lock poisoned");
        for (artifact, note) in passed_over {
            notices.record(&artifact, "document.load", &[format!("{NOTICE_WARNING_PREFIX}{note}")], semio_os_mcp_foundation::clock::now_ms());
        }
        notices.of(artifact_id)''')

hunk(ROUTING, '''    loads: std::sync::atomic::AtomicU64,
}''', '''    loads: std::sync::atomic::AtomicU64,
    windows: std::sync::atomic::AtomicU64,
    whole_only: std::sync::atomic::AtomicBool,
}''')
hunk(ROUTING, '''    /// 🔢️ The document loads the gateway started in a guest.''', '''    /// 🔢️ The loads among them that opened by a saved head.
    pub fn windows(&self) -> u64 {
        self.windows.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// 🐘️ Makes the gateway load every document whole, as the reference of a law.
    pub fn load_whole_only(&self) {
        self.whole_only.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// 🔢️ The document loads the gateway started in a guest.''')
hunk(TESTS, '''/// 🔂️ Saves appended to the stored log and heads written behind a command''', '''#[path = "🪟️history-window/🦀️.rs"]
mod history_window_laws;

/// 🔂️ Saves appended to the stored log and heads written behind a command''')

hunk(CARGO, 'semio-os-store-test-support = { path = "../../../../🏪️store/🧰️test-support/📦️packages/🦀️rust" }\n', 'semio-os-store-test-support = { path = "../../../../🏪️store/🧰️test-support/📦️packages/🦀️rust" }\nsemio-os-kernel = { path = "../../../../../📦️packages/🦀️rust", features = ["sync", "ureq", "protocol-laws"] }\n')

planned, done, failed = {}, 0, []
for path, old, new in EDITS:
    text = planned.get(path)
    if text is None: text = open(os.path.join(root, path), encoding='utf8').read()
    if new in text: done += 1
    elif text.count(old) != 1: failed.append((path[-60:], text.count(old), old[:70]))
    else: text = text.replace(old, new)
    planned[path] = text
files = {os.path.join(root, target): open(os.path.join(here, source), encoding='utf8').read() for source, target in FILES.items()}
current = all(os.path.exists(target) and open(target, encoding='utf8').read() == text for target, text in files.items())
for f in failed: print('anchor', f[1], 'times in', f[0], repr(f[2]))
if failed: sys.exit(1)
if '--check' in args:
    print('applied' if done == len(EDITS) and current else f'anchors hold, {len(EDITS) - done} hunks to apply'); sys.exit()
for path, text in planned.items():
    open(os.path.join(root, path), 'w', encoding='utf8').write(text)
for target, text in files.items():
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, 'w', encoding='utf8').write(text)
print('already applied' if done == len(EDITS) and current else f'{len(EDITS) - done} hunks applied, {len(files)} files written')
