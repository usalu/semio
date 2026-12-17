use semio_os_store_sync_native::{BlobClosureProgress, FolderEventLogStorage};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn indexed_prefix_reads_are_cancellable_and_leave_the_writer_free() {
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let folder = output.join(format!("indexed-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let store = FolderEventLogStorage::new(folder.clone());
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let second = std::fs::read(output.join("next.spb")).unwrap();
        let root = &semio_framework_hash::hash_bytes(&first);
        let next = &semio_framework_hash::hash_bytes(&second);
        store.put_blob_page(root, &first, &|| false).await.unwrap();
        store.put_blob_page(next, &second, &|| false).await.unwrap();
        let mut indexed = 0;
        let mut reader = store.open_blob_reader(&|| false, &mut |progress| {
            if matches!(progress, BlobClosureProgress::Indexing { .. }) { indexed += 1; }
        }).unwrap();
        assert_eq!(indexed, 2);
        let appended = b"belongs to a newer verified prefix";
        let appended_hash = semio_framework_hash::hash_bytes(appended);
        store.put_blob_page(&appended_hash, appended, &|| false).await.unwrap();
        let mut bytes = vec![0; 65536];
        let length = reader.read_page(root, &mut bytes, &|| false).unwrap().unwrap();
        assert_eq!(&bytes[..length], first);
        assert_eq!(reader.read_page(next, &mut bytes, &|| true).unwrap_err().kind(), ErrorKind::Interrupted);
        let length = reader.read_page(next, &mut bytes, &|| false).unwrap().unwrap();
        assert_eq!(&bytes[..length], second);
        assert_eq!(reader.read_page(&appended_hash, &mut bytes, &|| false).unwrap(), None);
        drop(reader);
        let mut fresh = store.open_blob_reader(&|| false, &mut |_| {}).unwrap();
        let length = fresh.read_page(&appended_hash, &mut bytes, &|| false).unwrap().unwrap();
        assert_eq!(&bytes[..length], appended);
        drop(fresh);
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
    });
}

#[test]
fn detached_export_allows_an_unrelated_durable_append_between_pages() {
    use semio_os_store_sync_native::BlobClosureRef;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let folder = output.join(format!("indexed-export-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let store = FolderEventLogStorage::new(folder.clone());
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let second = std::fs::read(output.join("next.spb")).unwrap();
        let root = semio_framework_hash::hash_bytes(&first);
        let next = semio_framework_hash::hash_bytes(&second);
        store.put_blob_page(&root, &first, &|| false).await.unwrap();
        store.put_blob_page(&next, &second, &|| false).await.unwrap();
        let appended = b"unrelated durable media during export";
        let appended_hash = semio_framework_hash::hash_bytes(appended);
        let mut append = None;
        let mut bytes = Vec::new();
        store.write_blob_closure(
            &[BlobClosureRef { root: &root, size: 80000, pages: 2 }],
            &mut bytes,
            &|| false,
            &mut |progress| {
                if append.is_none() && matches!(progress, BlobClosureProgress::Payload { .. }) {
                    append = Some(store.begin_blob_batch(&|| false).and_then(|mut batch| {
                        batch.append_page(&appended_hash, appended, 1, &|| false)?;
                        batch.finish(&|| false)
                    }));
                }
            },
        ).unwrap();
        let appended = append.expect("export offered the first payload");
        if appended.is_ok() {
            let mut reader = store.open_blob_reader(&|| false, &mut |_| {}).unwrap();
            let mut page = [0; 128];
            let length = reader.read_page(&appended_hash, &mut page, &|| false).unwrap().unwrap();
            assert_eq!(&page[..length], b"unrelated durable media during export");
        }
        std::fs::remove_dir_all(&folder).unwrap();
        appended.unwrap();
        let canonical = std::fs::read(output.join("portable.canonical")).unwrap();
        let browser = std::fs::read(output.join("portable.browser")).unwrap();
        assert_eq!(bytes, browser[24 + canonical.len()..]);
    });
}

#[path = "native-snapshot-scope.rs"]
mod native_snapshot_scope;
#[path = "native-snapshot-folder.rs"]
mod native_snapshot_folder;

#[test]
fn replacing_a_snapshot_never_returns_or_reuses_the_retired_worker_result() {
    use native_snapshot_folder::NativeSnapshotFolder;
    use native_snapshot_scope::{Root, digest};
    use serde_json::json;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let folder = output.join(format!("indexed-scope-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let store = FolderEventLogStorage::new(folder.clone());
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let second = std::fs::read(output.join("next.spb")).unwrap();
        let hash = semio_framework_hash::hash_bytes(&first);
        let successor = semio_framework_hash::hash_bytes(&second);
        let root = Root { digest: digest(&hash).unwrap(), size: 80000, pages: 2 };
        store.put_blob_page(&hash, &first, &|| false).await.unwrap();
        store.put_blob_page(&successor, &second, &|| false).await.unwrap();
        let stage = |owner: &mut NativeSnapshotFolder, operation| {
            owner.accept(&json!({"kind":"root","operation":operation,"ordinal":0,"root":hash,"size":root.size,"pages":root.pages}).to_string()).unwrap();
            owner.accept(&json!({"kind":"complete","operation":operation,"roots":1}).to_string()).unwrap();
        };
        let mut owner = NativeSnapshotFolder::default();
        owner.remember(&[root]).unwrap();
        stage(&mut owner, 1);
        let retired = owner.begin(root.digest).unwrap().read(&store, &|| true, &mut |_| {});
        owner.accept(r#"{"kind":"close","operation":1}"#).unwrap();
        stage(&mut owner, 2);
        let pending = owner.begin(root.digest).unwrap();
        assert_eq!(owner.finish(retired).unwrap_err().kind(), ErrorKind::Interrupted);
        let refused = pending.refused(std::io::Error::from(ErrorKind::WouldBlock));
        assert_eq!(owner.finish(refused).unwrap_err().kind(), ErrorKind::WouldBlock);
        let mut indexed = 0;
        let mut progress = |event| if matches!(event, BlobClosureProgress::Indexing { .. }) { indexed += 1 };
        let current = owner.begin(root.digest).unwrap().read(&store, &|| true, &mut progress);
        assert_eq!(owner.finish(current).unwrap(), first);
        let next = owner.begin(digest(&successor).unwrap()).unwrap().read(&store, &|| true, &mut progress);
        assert_eq!(owner.finish(next).unwrap(), second);
        assert_eq!(indexed, 2);
        drop(owner);
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
    });
}

#[path = "native-snapshot-route.rs"]
mod native_snapshot_route;
#[path = "native-scoped-page.rs"]
mod native_page_publication;

#[test]
fn kernel_acknowledgements_keep_the_effects_original_request() {
    use native_snapshot_route::{Admission, CAPABILITY, EXTENSION, NativeSnapshotRoute};
    use native_snapshot_scope::{Root, digest};
    use semio_framework::kernel::{Effect, Event, RequestId, RequestOutcome};
    use serde_json::json;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let folder = output.join(format!("indexed-kernel-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let store = FolderEventLogStorage::new(folder.clone());
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let next = std::fs::read(output.join("next.spb")).unwrap();
        let hash = semio_framework_hash::hash_bytes(&first);
        let successor = semio_framework_hash::hash_bytes(&next);
        let mut writer = native_page_publication::NativePagePublication::from_first_page(17, &next).unwrap();
        assert_eq!(writer.put(&17, &next, &store, &|_| true, &|| false).await.unwrap(), (1, successor));
        assert_eq!(writer.durable_reference(&17, &|_| true, &|| false).unwrap(), None);
        assert!(writer.durable_reference(&18, &|_| true, &|| false).is_err());
        assert_eq!(writer.put(&17, &first, &store, &|_| true, &|| false).await.unwrap(), (0, hash.clone()));
        let (root_digest, size, pages) = writer.durable_reference(&17, &|_| true, &|| false).unwrap().unwrap();
        assert_eq!(root_digest, digest(&hash).unwrap());
        let mut router = NativeSnapshotRoute::default();
        router.remember(&[Root { digest: root_digest, size, pages }]).unwrap();
        let fault = |error: std::io::Error| error.to_string().into_bytes();
        let extension = |request, packet| Effect::invoke_extension(RequestId(request), EXTENSION.into(), CAPABILITY.into(), packet);
        let root = extension(31, json!({"kind":"root","operation":1,"ordinal":0,"root":hash,"size":80000,"pages":2}).to_string());
        assert!(matches!(router.admit(root, fault), Admission::Reply(Event::Completed { req: RequestId(31), result: RequestOutcome::Ok(bytes) }) if bytes.is_empty()));
        let complete = extension(32, json!({"kind":"complete","operation":1,"roots":1}).to_string());
        assert!(matches!(router.admit(complete, fault), Admission::Reply(Event::Completed { req: RequestId(32), result: RequestOutcome::Ok(bytes) }) if bytes.is_empty()));
        let effect = Effect::BlobLoad { req: RequestId(33), hash };
        let Admission::Page(request) = router.admit(effect, fault) else { panic!("root request was not forwarded"); };
        let response = request.read(&store, &|| true, &mut |_| {});
        let close = extension(34, r#"{"kind":"close","operation":1}"#.into());
        assert!(matches!(router.admit(close, fault), Admission::Reply(Event::Completed { req: RequestId(34), result: RequestOutcome::Ok(bytes) }) if bytes.is_empty()));
        assert!(matches!(router.finish(response, fault), Event::Completed { req: RequestId(33), result: RequestOutcome::Err(_) }));
        let other = Effect::invoke_extension(RequestId(35), "unrelated".into(), CAPABILITY.into(), "{}".into());
        assert!(matches!(router.admit(other, fault), Admission::Pass(Effect::InvokeExtension { req: RequestId(35), .. })));
        drop(router);
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
    });
}

#[path = "native-snapshot-actor.rs"]
mod native_snapshot_actor;

#[test]
fn identical_reenrolled_actor_cannot_receive_another_actors_request() {
    use native_snapshot_actor::{ActorAdmission, NativeSnapshotActors};
    use native_snapshot_route::{CAPABILITY, EXTENSION};
    use native_snapshot_scope::{Root, digest};
    use semio_framework::kernel::{Effect, Event, RequestId, RequestOutcome};
    use serde_json::json;
    use std::sync::Arc;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let folder = output.join(format!("indexed-actor-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let store = Arc::new(FolderEventLogStorage::new(folder.clone()));
        let bytes = std::fs::read(output.join("root.spb")).unwrap();
        let hash = semio_framework_hash::hash_bytes(&bytes);
        store.put_blob_page(&hash, &bytes, &|| false).await.unwrap();
        let root = Root { digest: digest(&hash).unwrap(), size: 80000, pages: 2 };
        let fault = |error: std::io::Error| error.to_string().into_bytes();
        let stage = |actor: &Arc<native_snapshot_actor::NativeSnapshotActor>| {
            actor.remember(&[root]).unwrap();
            let root = json!({"kind":"root","operation":1,"ordinal":0,"root":hash,"size":80000,"pages":2}).to_string();
            let complete = json!({"kind":"complete","operation":1,"roots":1}).to_string();
            for (id, packet) in [(31, root), (32, complete)] {
                let command = Effect::invoke_extension(RequestId(id), EXTENSION.into(), CAPABILITY.into(), packet);
                assert!(matches!(actor.admit(command, fault).unwrap(), ActorAdmission::Reply(Event::Completed { result: RequestOutcome::Ok(_), .. })));
            }
        };
        let load = || Effect::BlobLoad { req: RequestId(33), hash: hash.clone() };
        let mut actors = NativeSnapshotActors::default();
        actors.open(7).unwrap();
        let old = actors.bind(7, store.clone()).unwrap();
        assert_eq!(actors.open(7).unwrap_err().kind(), ErrorKind::AlreadyExists);
        stage(&old);
        let ActorAdmission::Page(page) = old.admit(load(), fault).unwrap() else { panic!("old page refused") };
        let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(
            semio_framework_async::ProcessKind::HeadlessBatch, 1));
        let receipt = page.read_on(&pool, |_| {}).await.unwrap().unwrap();
        actors.retire(7, &old).unwrap();
        assert!(old.admit(load(), fault).is_err());
        actors.open(7).unwrap();
        let next = actors.bind(7, store.clone()).unwrap();
        stage(&next);
        assert!(actors.retire(7, &old).is_err());
        assert!(Arc::ptr_eq(&next, actors.actor(7).as_ref().unwrap()));
        let ActorAdmission::Page(page) = next.admit(load(), fault).unwrap() else { panic!("next page refused") };
        assert_eq!(next.finish(receipt, fault).unwrap_err().kind(), ErrorKind::Interrupted);
        let receipt = page.refused(std::io::Error::from(ErrorKind::WouldBlock));
        assert!(matches!(next.finish(receipt, fault).unwrap(), Event::Completed { req: RequestId(33), result: RequestOutcome::Err(_) }));
        let ActorAdmission::Page(page) = next.admit(load(), fault).unwrap() else { panic!("cancellable page refused") };
        let (entered, wait) = std::sync::mpsc::sync_channel(1);
        let (resume, resumed) = std::sync::mpsc::sync_channel(1);
        let mut entered = Some(entered);
        let progress_actor = next.clone();
        let cancelled = page.key();
        let mut pending = Box::pin(page.read_on(&pool, move |progress| {
            progress_actor.record_progress(cancelled, progress);
            if let Some(send) = entered.take() {
                send.send(()).unwrap();
                resumed.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            }
        }));
        let waker = std::task::Waker::noop();
        let mut context = std::task::Context::from_waker(waker);
        assert!(std::future::Future::poll(pending.as_mut(), &mut context).is_pending());
        wait.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        assert!(next.take_progress().is_some());
        drop(pending);
        next.record_progress(cancelled, BlobClosureProgress::Payload { done: 1 });
        assert!(next.take_progress().is_none());
        let ActorAdmission::Page(page) = next.admit(load(), fault).unwrap() else { panic!("retry refused") };
        resume.send(()).unwrap();
        let receipt = page.read_on(&pool, |_| {}).await.unwrap().unwrap();
        assert!(matches!(next.finish(receipt, fault).unwrap(), Event::Completed { req: RequestId(33), result: RequestOutcome::Ok(page) } if page == bytes));
        actors.retire(7, &next).unwrap();
        drop(next);
        drop(old);
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
    });
}

type ProgramFault = String;
use native_snapshot_actor::NativeSnapshotActors;
use semio_framework::kernel::{Effect, Event, RequestId, RequestOutcome};
extern crate semio_os_kernel as protocol;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct ExchangeOutcome {
    effects: Vec<Effect>,
    new_turns: usize,
    frames: Vec<protocol::AppFrame>,
}

impl ExchangeOutcome {
    fn absorb(&mut self, later: Self) -> Result<(), String> {
        self.effects.extend(later.effects);
        self.new_turns += later.new_turns;
        self.frames.extend(later.frames);
        Ok(())
    }
}

#[derive(Default)]
struct KernelClient {
    native_snapshot_actors: Arc<Mutex<NativeSnapshotActors>>,
    completed: Mutex<Vec<(u32, Event)>>,
    commands: Mutex<Vec<(u32, protocol::AppCommand)>>,
    outcomes: Mutex<std::collections::VecDeque<ExchangeOutcome>>,
}

fn renderer_worker_pool() -> semio_framework_async::WorkerPool {
    use semio_framework_async::{ProcessKind, WorkerPool, WorkerPoolConfig};
    static POOL: std::sync::OnceLock<WorkerPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| WorkerPool::new(WorkerPoolConfig::new(ProcessKind::HeadlessBatch, 1))).clone()
}

impl KernelClient {
    async fn exchange_commands(&self, actor: u32, mut commands: Vec<protocol::AppCommand>) -> Result<ExchangeOutcome, ProgramFault> {
        assert_eq!(commands.len(), 1);
        self.commands.lock().unwrap().push((actor, commands.pop().unwrap()));
        self.outcomes.lock().unwrap().pop_front().ok_or_else(|| "fixture command missing a response".into())
    }

    async fn exchange_original_media(&self, _: u32, _: Event) -> Result<ExchangeOutcome, ProgramFault> {
        self.outcomes.lock().unwrap().pop_front().ok_or_else(|| "fixture folder event missing a response".into())
    }

    async fn exchange_events_on_actor(&self, actor: u32, mut events: Vec<Event>) -> Result<ExchangeOutcome, ProgramFault> {
        assert_eq!(events.len(), 1);
        self.completed.lock().unwrap().push((actor, events.pop().unwrap()));
        Ok(ExchangeOutcome { effects: Vec::new(), new_turns: 1, ..Default::default() })
    }
}

#[path = "native-snapshot-kernel-adapter.rs"]
mod native_snapshot_kernel_adapter;

#[test]
fn the_kernel_pipeline_binds_durable_roots_and_reenters_only_the_original_actor() {
    use native_snapshot_route::{CAPABILITY, EXTENSION};
    use native_snapshot_scope::{Root, digest};
    use serde_json::json;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let folder = output.join(format!("indexed-pipeline-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let store = Arc::new(FolderEventLogStorage::new(folder.clone()));
        let bytes = std::fs::read(output.join("root.spb")).unwrap();
        let hash = semio_framework_hash::hash_bytes(&bytes);
        store.put_blob_page(&hash, &bytes, &|| false).await.unwrap();
        let roots = [Root { digest: digest(&hash).unwrap(), size: 80000, pages: 2 }];
        let client = KernelClient::default();
        assert!(client.remember_native_snapshot_roots(7, store.clone(), &roots).is_err());
        client.native_snapshot_actors.lock().unwrap().open(7).unwrap();
        client.remember_native_snapshot_roots(7, store.clone(), &roots).unwrap();
        let extension = |req, packet| Effect::invoke_extension(RequestId(req), EXTENSION.into(), CAPABILITY.into(), packet);
        let effects = vec![
            extension(41, json!({"kind":"root","operation":1,"ordinal":0,"root":hash,"size":80000,"pages":2}).to_string()),
            extension(42, r#"{"kind":"complete","operation":1,"roots":1}"#.into()),
            Effect::BlobLoad { req: RequestId(43), hash },
            extension(44, r#"{"kind":"close","operation":1}"#.into()),
            Effect::invoke_extension(RequestId(45), "unrelated".into(), CAPABILITY.into(), "{}".into()),
        ];
        let result = client.settle_native_snapshot_effects(7, ExchangeOutcome { effects, new_turns: 0, ..Default::default() }).await.unwrap();
        assert_eq!(result.new_turns, 4);
        assert!(matches!(result.effects.as_slice(), [Effect::InvokeExtension { req: RequestId(45), .. }]));
        let replies = client.completed.lock().unwrap();
        assert!(matches!(replies.as_slice(), [
            (7, Event::Completed { req: RequestId(41), result: RequestOutcome::Ok(plan) }),
            (7, Event::Completed { req: RequestId(42), result: RequestOutcome::Ok(ready) }),
            (7, Event::Completed { req: RequestId(43), result: RequestOutcome::Ok(read) }),
            (7, Event::Completed { req: RequestId(44), result: RequestOutcome::Ok(close) }),
        ] if plan.is_empty() && ready.is_empty() && *read == bytes && close.is_empty()));
        drop(replies);
        client.native_snapshot_actors.lock().unwrap().retire_instance(7).unwrap();
        assert!(client.remember_native_snapshot_roots(7, store.clone(), &roots).is_err());
        drop(client);
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
    });
}

#[path = "native-portable-raster-archive.rs"]
mod native_portable_raster_archive;

#[test]
fn the_native_portable_container_matches_the_browser_and_restores_exact_pages() {
    use native_portable_raster_archive as portable;
    use std::io::{Cursor, Read, Seek, SeekFrom};
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let directory = output.join(format!("indexed-portable-{}", std::process::id()));
        let folder = FolderEventLogStorage::new(directory.join("export"));
        let delivered = FolderEventLogStorage::new(directory.join("import"));
        let canonical = std::fs::read(output.join("portable.canonical")).unwrap();
        let example: serde_json::Value = serde_json::from_str(include_str!("portable-native-wire.json")).unwrap();
        let archive = semio_os_kernel::channel::decode_document_archive_bytes(&canonical).await.unwrap();
        let extent = example["pack"]["length"].as_u64().unwrap() as usize;
        let stride = example["pack"]["byteStride"].as_u64().unwrap() as usize;
        assert_eq!(archive.parent_pack, (0..extent).map(|offset| (offset * stride) as u8).collect::<Vec<_>>());
        assert_eq!(archive.parent_spr, serde_json::from_value::<Vec<u8>>(example["history"].clone()).unwrap());
        assert!(archive.members.is_empty());
        let roster = std::fs::read(output.join("portable.roster")).unwrap();
        let expected = std::fs::read(output.join("portable.browser")).unwrap();
        let roots = portable::decode_roster(&roster).unwrap();
        assert_eq!((roots[0].size, roots[0].pages), (80000, 2));
        let mut duplicate = roster.clone();
        duplicate[5] = 2;
        duplicate.extend_from_slice(&roster[6..]);
        assert!(portable::decode_roster(&duplicate).is_err());
        assert!(portable::decode_roster(&roster[..roster.len()-1]).is_err());
        for name in ["root.spb", "next.spb"] {
            let bytes = std::fs::read(output.join(name)).unwrap();
            let hash = semio_framework_hash::hash_bytes(&bytes);
            folder.put_blob_page(&hash, &bytes, &|| false).await.unwrap();
        }
        let mut actual = Vec::new();
        let mut last = (0, 0);
        portable::write(&canonical, &roots, &folder, &mut actual, &|| false, &mut |at, total| {
            assert!(last.0 <= at && at <= total);
            last = (at, total);
        }).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(last, (actual.len() as u64, actual.len() as u64));
        let header: &[u8;24] = (&actual[..24]).try_into().unwrap();
        assert!(portable::PortableRanges::from_header(header, actual.len() as u64 + 1).is_err());
        let ranges = portable::PortableRanges::from_header(header, actual.len() as u64).unwrap();
        let mut source = Cursor::new(actual.as_slice());
        let mut window = portable::ArchiveWindow::new(&mut source, ranges.canonical.clone()).unwrap();
        let mut candidate = Vec::new();
        window.read_to_end(&mut candidate).unwrap();
        assert_eq!(candidate, canonical);
        assert!(window.seek(SeekFrom::Current(1)).is_err());

        let mut tampered = actual.clone();
        *tampered.last_mut().unwrap() ^= 1;
        assert!(portable::restore(&mut Cursor::new(tampered), ranges.clone(), &roots, &delivered, &|| false, &mut |_| {}).await.is_err());
        assert!(!delivered.event_path().exists());
        assert_eq!(portable::restore(&mut source, ranges.clone(), &roots, &delivered, &|| true, &mut |_| {}).await.unwrap_err().kind(), ErrorKind::Interrupted);
        portable::restore(&mut source, ranges, &roots, &delivered, &|| false, &mut |_| {}).await.unwrap();
        let rollback = FolderEventLogStorage::new(directory.join("cancel-mid-persist"));
        let cancelled = std::cell::Cell::new(false);
        let mut fresh = Cursor::new(actual.as_slice());
        let rollback_ranges = portable::PortableRanges::from_header(header, actual.len() as u64).unwrap();
        let failure = portable::restore(&mut fresh, rollback_ranges, &roots, &rollback, &|| cancelled.get(),
            &mut |event| {
                if let semio_os_store_sync_native::BlobClosureImportProgress::Persisting { done, total } = event {
                    if done > 0 && done < total { cancelled.set(true); }
                }
            }).await.unwrap_err();
        assert_eq!(failure.kind(), ErrorKind::Interrupted);
        assert!(cancelled.get());
        assert!(portable::write(&canonical, &roots, &rollback, &mut Vec::new(), &|| false, &mut |_, _| {}).is_err());
        let mut repeated = Vec::new();
        portable::write(&canonical, &roots, &delivered, &mut repeated, &|| false, &mut |_, _| {}).unwrap();
        assert_eq!(repeated, expected);

        let empty_folder = FolderEventLogStorage::new(directory.join("no-raster"));
        let mut empty = Vec::new();
        portable::write(&canonical, &[], &empty_folder, &mut empty, &|| false, &mut |_, _| {}).unwrap();
        let header: &[u8;24] = (&empty[..24]).try_into().unwrap();
        let ranges = portable::PortableRanges::from_header(header, empty.len() as u64).unwrap();
        portable::restore(&mut Cursor::new(empty), ranges, &[], &empty_folder, &|| false, &mut |_| {}).await.unwrap();
        assert!(!empty_folder.event_path().exists());
        drop((folder, delivered, empty_folder));
        std::fs::remove_dir_all(&directory).unwrap();
    });
}

#[test]
fn the_portable_import_uses_only_the_original_guest_plan_and_reads_every_page_in_order() {
    use native_portable_raster_archive::PortableImport;
    use serde_json::json;
    use std::io::Cursor;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let directory = output.join(format!("indexed-portable-owner-{}", std::process::id()));
        let folder = Arc::new(FolderEventLogStorage::new(directory.clone()));
        let expected = std::fs::read(output.join("portable.browser")).unwrap();
        let canonical = std::fs::read(output.join("portable.canonical")).unwrap();
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let next = std::fs::read(output.join("next.spb")).unwrap();
        let root = semio_framework_hash::hash_bytes(&first);
        let successor = semio_framework_hash::hash_bytes(&next);
        let mut import = PortableImport::open(Cursor::new(expected), 11, folder.clone()).unwrap();
        assert_eq!(import.read_canonical(&|| true, &mut |_, _| {}).unwrap_err().kind(), ErrorKind::Interrupted);
        assert_eq!(import.read_canonical(&|| false, &mut |_, _| {}).unwrap(), canonical);
        let row = |operation, ordinal| json!({"kind":"root","operation":operation,"ordinal":ordinal,"root":root,"size":80000,"pages":2}).to_string();
        let complete = r#"{"kind":"complete","operation":11,"roots":1}"#;
        for packet in [row(12,0), row(11,1), complete.into()] {
            assert!(import.accept_plan(&packet, &|| false, &mut |_| {}).await.is_err());
            assert!(!folder.event_path().exists());
        }
        import.accept_plan(&row(11,0), &|| false, &mut |_| {}).await.unwrap();
        import.accept_plan(&row(11,0), &|| false, &mut |_| {}).await.unwrap();
        assert!(import.read_page(&root, &|| false).is_err());
        assert_eq!(import.accept_plan(complete, &|| true, &mut |_| {}).await.unwrap_err().kind(), ErrorKind::Interrupted);
        assert!(!folder.event_path().exists());
        import.accept_plan(complete, &|| false, &mut |_| {}).await.unwrap();
        import.accept_plan(complete, &|| false, &mut |_| {}).await.unwrap();
        assert!(import.accept_plan(&row(11,0), &|| false, &mut |_| {}).await.is_err());
        assert!(!import.roots().is_some());
        assert!(import.read_page(&successor, &|| false).is_err());
        assert_eq!(import.read_page(&root, &|| false).unwrap(), first);
        assert_eq!(import.read_page(&root, &|| false).unwrap(), first);
        assert!(!import.roots().is_some());
        let event = import.reply(Effect::BlobLoad { req: RequestId(222), hash: successor }, &|| false,
            &mut |_| {}, |error| error.to_string().into_bytes()).await.unwrap();
        assert!(matches!(event, Event::Completed { req: RequestId(222), result: RequestOutcome::Ok(bytes) } if bytes == next));
        assert!(import.roots().is_some());
        assert!(import.read_page(&root, &|| false).is_err());
        let mut raw = PortableImport::open(Cursor::new(canonical.clone()), 11, folder.clone()).unwrap();
        assert!(!raw.has_closure());
        assert_eq!(raw.read_canonical(&|| false, &mut |_, _| {}).unwrap(), canonical);
        raw.accept_plan(&row(11,0), &|| false, &mut |_| {}).await.unwrap();
        assert!(raw.accept_plan(complete, &|| false, &mut |_| {}).await.is_err());
        assert!(raw.roots().is_none());
        let mut raw = PortableImport::open(Cursor::new(canonical), 11, folder.clone()).unwrap();
        raw.accept_plan(r#"{"kind":"complete","operation":11,"roots":0}"#, &|| false, &mut |_| {}).await.unwrap();
        assert_eq!(raw.roots().unwrap(), &[]);
        drop((folder, import, raw));
        std::fs::remove_dir_all(&directory).unwrap();
    });
}


#[path = "native-portable-kernel-adapter.rs"]
mod native_portable_kernel_adapter;

#[test]
fn the_portable_worker_returns_correlated_plan_and_page_replies_only_to_the_live_actor() {
    use semio_framework_async::CancelToken;
    use serde_json::json;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let directory = output.join(format!("indexed-portable-route-{}", std::process::id()));
        let folder = Arc::new(FolderEventLogStorage::new(directory.clone()));
        let input = || std::fs::File::open(output.join("portable.browser")).unwrap();
        let canonical = std::fs::read(output.join("portable.canonical")).unwrap();
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let next = std::fs::read(output.join("next.spb")).unwrap();
        let root = semio_framework_hash::hash_bytes(&first);
        let successor = semio_framework_hash::hash_bytes(&next);
        let client = KernelClient::default();
        client.native_snapshot_actors.lock().unwrap().open(7).unwrap();
        let cancel = CancelToken::root_now();
        let (mut owner, bytes) = client.prepare_native_archive_transfer(7, 11, input(), folder.clone(), &cancel, |_, _| {}).await.unwrap();
        assert_eq!(bytes, canonical);
        let extension = |req, packet| Effect::invoke_extension(RequestId(req), "semio.framework".into(), "document-archive.blob-plan".into(), packet);
        let effects = vec![
            extension(41, json!({"kind":"root","operation":11,"ordinal":0,"root":root,"size":80000,"pages":2}).to_string()),
            extension(42, r#"{"kind":"complete","operation":11,"roots":1}"#.into()),
            Effect::BlobLoad { req: RequestId(43), hash: root.clone() },
            Effect::BlobLoad { req: RequestId(44), hash: successor },
            Effect::invoke_extension(RequestId(45), "unrelated".into(), "document-archive.blob-plan".into(), "{}".into()),
        ];
        let result = client.settle_native_archive_effects(&mut owner, ExchangeOutcome { effects, new_turns: 0, ..Default::default() }, &cancel, Arc::new(|_| {})).await.unwrap();
        assert_eq!(result.new_turns, 4);
        assert!(matches!(result.effects.as_slice(), [Effect::InvokeExtension { req: RequestId(45), .. }]));
        let replies = client.completed.lock().unwrap();
        assert!(matches!(replies.as_slice(), [
            (7, Event::Completed { req: RequestId(41), result: RequestOutcome::Ok(plan) }),
            (7, Event::Completed { req: RequestId(42), result: RequestOutcome::Ok(ready) }),
            (7, Event::Completed { req: RequestId(43), result: RequestOutcome::Ok(a) }),
            (7, Event::Completed { req: RequestId(44), result: RequestOutcome::Ok(b) }),
        ] if plan.is_empty() && ready.is_empty() && *a == first && *b == next));
        drop(replies);
        owner.finish().unwrap();
        client.native_snapshot_actors.lock().unwrap().open(9).unwrap();
        let (mut retired, _) = client.prepare_native_archive_transfer(9, 17, input(), folder.clone(), &cancel, |_, _| {}).await.unwrap();
        client.native_snapshot_actors.lock().unwrap().retire_instance(9).unwrap();
        client.native_snapshot_actors.lock().unwrap().open(9).unwrap();
        let effects = vec![Effect::BlobLoad { req: RequestId(45), hash: root }];
        assert!(client.settle_native_archive_effects(&mut retired, ExchangeOutcome { effects, new_turns: 0, ..Default::default() }, &cancel, Arc::new(|_| {})).await.is_err());
        assert_eq!(client.completed.lock().unwrap().len(), 4);
        drop((folder, client, retired));
        std::fs::remove_dir_all(&directory).unwrap();
    });
}

#[path = "native-portable-kernel-drive.rs"]
mod native_portable_kernel_drive;

#[test]
fn the_kept_folder_uses_the_real_archive_host_poll_ack_and_high_operation() {
    use native_portable_kernel_drive::NativeArchiveContinuation;
    use protocol::{AppCommand, AppFrame, DocumentArchiveLoadHost, DocumentArchiveLoadState, DocumentArchiveLoadStatus};
    use semio_framework_async::CancelToken;
    use serde_json::json;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let directory = output.join(format!("indexed-portable-reopen-{}", std::process::id()));
        let folder = Arc::new(FolderEventLogStorage::new(directory.clone()));
        let first = std::fs::read(output.join("root.spb")).unwrap();
        let second = std::fs::read(output.join("next.spb")).unwrap();
        let root = semio_framework_hash::hash_bytes(&first);
        let successor = semio_framework_hash::hash_bytes(&second);
        folder.put_blob_page(&root, &first, &|| false).await.unwrap();
        folder.put_blob_page(&successor, &second, &|| false).await.unwrap();
        let client = KernelClient::default();
        client.native_snapshot_actors.lock().unwrap().open(7).unwrap();
        let key = protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadKey {
            instance: 7, activation: 3, lifetime: 9, sequence: 23,
        };
        let operation = key.operation().unwrap();
        let owner = client.prepare_native_kept_archive_transfer(7, operation, folder.clone()).unwrap();
        assert!(client.prepare_native_kept_archive_transfer(7, operation, folder.clone()).is_err());
        let archive_effect = |req, packet| Effect::invoke_extension(RequestId(req), "semio.framework".into(), "document-archive.blob-plan".into(), packet);
        let ready = DocumentArchiveLoadStatus { operation, state: DocumentArchiveLoadState::Ready, completed: 2, total: 2, ahead: 0, fault: Vec::new() };
        client.outcomes.lock().unwrap().extend([
            ExchangeOutcome { 
                effects: vec![
                    archive_effect(10, json!({"kind":"complete","operation":operation,"roots":0}).to_string()),
                    archive_effect(11, json!({"kind":"root","operation":operation.to_string(),"ordinal":0,"root":root,"size":80000,"pages":2}).to_string()),
                    archive_effect(12, json!({"kind":"complete","operation":operation.to_string(),"roots":1}).to_string()),
                    Effect::BlobLoad { req: RequestId(13), hash: root },
                    Effect::BlobLoad { req: RequestId(14), hash: successor },
                ],
                frames: vec![AppFrame::DocumentArchiveLoad { in_reply_to: 30, status: ready }],
                ..Default::default()
            },
            ExchangeOutcome { frames: vec![AppFrame::Done { in_reply_to: 31 }], ..Default::default() },
        ]);
        let cancel = CancelToken::root_now();
        let transfer = NativeArchiveContinuation { owner, cancel: &cancel, progress: Arc::new(|_| {}) };
        let mut next = 29;
        let mut progress = Vec::new();
        client.drive_native_archive(7, DocumentArchiveLoadHost::admitted(operation), || { next+=1; next },
            &|| false, &mut |status| progress.push(status.completed), async |_| {}, |_| "fault".into(), Some(transfer)).await.unwrap();
        assert_eq!(progress, vec![2]);
        assert!(matches!(client.commands.lock().unwrap().as_slice(), [
            (7, AppCommand::PollDocumentArchiveLoad { seq: 30, operation: polled }),
            (7, AppCommand::AcknowledgeDocumentArchiveLoad { seq: 31, operation: acknowledged }),
        ] if *polled == operation && *acknowledged == operation));
        assert!(matches!(client.completed.lock().unwrap().as_slice(), [
            (7, Event::Completed { req: RequestId(10), result: RequestOutcome::Err(_) }),
            (7, Event::Completed { req: RequestId(11), result: RequestOutcome::Ok(_) }),
            (7, Event::Completed { req: RequestId(12), result: RequestOutcome::Ok(_) }),
            (7, Event::Completed { req: RequestId(13), result: RequestOutcome::Ok(a) }),
            (7, Event::Completed { req: RequestId(14), result: RequestOutcome::Ok(b) }),
        ] if *a == first && *b == second));
        assert!(client.prepare_native_kept_archive_transfer(7, operation, folder.clone()).is_ok());
        drop((folder, client));
        std::fs::remove_dir_all(&directory).unwrap();
    });
}

#[test]
fn the_same_actor_never_opens_snapshot_and_archive_page_routes_together() {
    use native_snapshot_route::{CAPABILITY, EXTENSION};
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let directory = output.join(format!("indexed-exclusive-{}", std::process::id()));
        let folder = Arc::new(FolderEventLogStorage::new(directory));
        let client = KernelClient::default();
        client.native_snapshot_actors.lock().unwrap().open(7).unwrap();
        client.remember_native_snapshot_roots(7, folder.clone(), &[]).unwrap();
        let extension = |req, packet| Effect::invoke_extension(RequestId(req), EXTENSION.into(), CAPABILITY.into(), packet);
        let turn = |effect| ExchangeOutcome { effects: vec![effect], ..Default::default() };
        let open = |operation| format!(r#"{{"kind":"complete","operation":{operation},"roots":0}}"#);
        client.settle_native_snapshot_effects(7, turn(extension(11, open(1)))).await.unwrap();
        assert!(client.prepare_native_kept_archive_transfer(7, 12, folder.clone()).is_err());
        client.settle_native_snapshot_effects(7, turn(extension(12, r#"{"kind":"close","operation":1}"#.into()))).await.unwrap();
        let archive = client.prepare_native_kept_archive_transfer(7, 12, folder).unwrap();
        client.settle_native_snapshot_effects(7, turn(extension(13, open(2)))).await.unwrap();
        let result = client.settle_native_snapshot_effects(7, turn(Effect::BlobLoad { req: RequestId(14), hash: "0".repeat(64) })).await.unwrap();
        assert!(matches!(result.effects.as_slice(), [Effect::BlobLoad { req: RequestId(14), .. }]));
        drop(archive);
        client.settle_native_snapshot_effects(7, turn(extension(15, open(2)))).await.unwrap();
        assert!(matches!(client.completed.lock().unwrap().as_slice(), [
            (7, Event::Completed { req: RequestId(11), result: RequestOutcome::Ok(_) }),
            (7, Event::Completed { req: RequestId(12), result: RequestOutcome::Ok(_) }),
            (7, Event::Completed { req: RequestId(13), result: RequestOutcome::Err(_) }),
            (7, Event::Completed { req: RequestId(15), result: RequestOutcome::Ok(_) }),
        ]));
    });
}

#[test]
#[ignore = "timing benchmark"]
fn large_raster_folder_reader_benchmark() {
    use std::time::Instant;
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT")).join("large-raster");
        let directory = output.join(format!("folder-{}", std::process::id()));
        let store = FolderEventLogStorage::new(directory.clone());
        let index: serde_json::Value = serde_json::from_slice(&std::fs::read(output.join("index.json")).unwrap()).unwrap();
        let hashes: Vec<String> = serde_json::from_value(index["identities"].clone()).unwrap();
        assert_eq!(hashes.len(), index["count"].as_u64().unwrap() as usize);
        for (page, hash) in hashes.iter().enumerate() {
            let bytes = std::fs::read(output.join(format!("{page}.spb"))).unwrap();
            store.put_blob_page(hash, &bytes, &|| false).await.unwrap();
        }
        let mut page = [0; 65536];
        let began = Instant::now();
        for hash in &hashes {
            let mut selected = store.open_blob_page_source(hash, &|| false).unwrap().unwrap();
            let extent = selected.seal().extent;
            let mut offset = 0;
            while offset < extent {
                let read = selected.read_next(&mut page[offset..extent], &|| false).unwrap();
                assert!(read > 0);
                offset += read;
            }
            assert_eq!(semio_framework_hash::hash_bytes(&page[..extent]), *hash);
        }
        let scanned = began.elapsed();
        let began = Instant::now();
        let mut reader = store.open_blob_reader(&|| false, &mut |_| {}).unwrap();
        for hash in &hashes {
            let extent = reader.read_page(hash, &mut page, &|| false).unwrap().unwrap();
            assert_eq!(semio_framework_hash::hash_bytes(&page[..extent]), *hash);
        }
        let indexed = began.elapsed();
        println!("{} raster bytes, {} pages: scan per page {:?}, shared exact index {:?}", index["bytes"], hashes.len(), scanned, indexed);
        drop((reader, store));
        std::fs::remove_dir_all(&directory).unwrap();
    });
}

#[test]
fn the_archive_driver_rejects_duplicate_original_replies_before_publication() {
    use protocol::{AppFrame, DocumentArchiveLoadHost};
    semio_framework_async::block_on(async {
        let client = KernelClient::default();
        client.outcomes.lock().unwrap().push_back(ExchangeOutcome {
            frames: vec![AppFrame::Done { in_reply_to: 30 }, AppFrame::Done { in_reply_to: 30 }],
            ..Default::default()
        });
        let result = client.drive_native_archive(7, DocumentArchiveLoadHost::new(Default::default()), || 30,
            &|| false, &mut |_| {}, async |_| {}, |_| "fault".into(), None).await;
        assert!(result.unwrap_err().contains("repeated answer for seq 30"));
        assert_eq!(client.commands.lock().unwrap().len(), 1);
    });
}

#[test]
fn the_folder_submit_authenticates_the_shell_response_before_polling() {
    use native_portable_kernel_drive::NativeArchiveContinuation;
    use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadAction, FolderArchiveLoadKey,
        FolderArchiveLoadReply, FolderArchiveLoadRequest};
    use semio_framework::kernel::{MessageEndpoint, PluginInstanceId};
    use semio_framework_async::CancelToken;
    semio_framework_async::block_on(async {
        let directory = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT")).join(format!("folder-wire-{}", std::process::id()));
        let folder = Arc::new(FolderEventLogStorage::new(directory));
        let client = KernelClient::default();
        client.native_snapshot_actors.lock().unwrap().open(7).unwrap();
        let key = FolderArchiveLoadKey { instance: 7, activation: 3, lifetime: 9, sequence: 23 };
        let request = FolderArchiveLoadRequest { key, action: FolderArchiveLoadAction::Publish };
        let owner = client.prepare_native_kept_archive_transfer(7, key.operation().unwrap(), folder).unwrap();
        let cancel = CancelToken::root_now();
        let mut transfer = NativeArchiveContinuation { owner, cancel: &cancel, progress: Arc::new(|_| {}) };
        let respond = |request, instance: &str| {
            let mut payload = Vec::with_capacity(FolderArchiveLoadReply::MAXIMUM_BYTES);
            assert!(FolderArchiveLoadReply::Submitted.encode_into(request, &mut payload));
            Effect::SendMessage { target: MessageEndpoint::Shell { instance: PluginInstanceId(instance.into()) }, payload }
        };
        let stale = FolderArchiveLoadRequest { key: FolderArchiveLoadKey { lifetime: 8, ..key }, ..request };
        client.outcomes.lock().unwrap().extend([
            ExchangeOutcome { effects: vec![respond(request, "8")], ..Default::default() },
            ExchangeOutcome { effects: vec![respond(stale, "7")], ..Default::default() },
            ExchangeOutcome { effects: vec![respond(request, "7"), respond(request, "7")], ..Default::default() },
            ExchangeOutcome { effects: vec![respond(request, "7")], ..Default::default() },
        ]);
        for _ in 0..3 {
            assert!(client.exchange_native_kept_archive(request, &mut transfer).await.is_err());
        }
        let result = client.exchange_native_kept_archive(request, &mut transfer).await.unwrap();
        assert_eq!(result, FolderArchiveLoadReply::Submitted);
        assert!(client.commands.lock().unwrap().is_empty());
    });
}

#[path = "🗑️generated/native-indexed-reader/folder-restore.rs"]
mod native_folder_restore;

#[test]
fn the_live_folder_driver_holds_the_sealed_source_and_its_lending_exchange_is_send() {
    use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadAction as Action,
        FolderArchiveLoadKey, FolderArchiveLoadReply as Reply, FolderArchiveLoadRequest};
    semio_framework_async::block_on(async {
        let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
        let directory = output.join(format!("indexed-folder-driver-{}", std::process::id()));
        let folder = FolderEventLogStorage::new(directory.clone());
        let bytes = std::fs::read(output.join("portable.canonical")).unwrap();
        folder.create_archive_if_absent("fixture", "drawing", &bytes).await.unwrap();
        let limit = native_folder_restore::NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES;
        let source = folder.open_archive_source("fixture", "drawing", limit, &|| false).unwrap().unwrap();
        let key = FolderArchiveLoadKey { instance: 7, sequence: 23, activation: 0, lifetime: 0 };
        let mut state = (Vec::new(), &bytes, key);
        let work = native_folder_restore::restore(&folder, source, key, "fixture", "drawing", || false, &mut state,
            |(observed, bytes, key), request: FolderArchiveLoadRequest<'_>| Box::pin(async move {
                assert_eq!(request.key.operation(), key.operation());
                assert_eq!(request.key.instance, 7);
                if matches!(request.action, Action::Begin { .. }) {
                    assert_eq!((request.key.activation, request.key.lifetime), (0,0));
                } else {
                    assert_eq!((request.key.activation, request.key.lifetime), (3,9));
                }
                Ok(match request.action {
                    Action::Begin { seal, document: "fixture", schema: "drawing" } if seal.bytes == bytes.len() =>
                        Reply::Admitted { activation: 3, lifetime: 9 },
                    Action::Page { offset, bytes: page } => {
                        assert_eq!(offset as usize, observed.len());
                        observed.extend_from_slice(page);
                        Reply::Received { through: observed.len() as u32 }
                    }
                    Action::Finish if observed == *bytes => Reply::Verified,
                    Action::Publish if observed == *bytes => Reply::Submitted,
                    _ => return Err("unexpected folder crossing".into()),
                })
            }));
        fn assert_send(_: &impl Send) {}
        assert_send(&work);
        work.await.unwrap();
        assert_eq!(state.0, bytes);
        drop(folder);
        std::fs::remove_dir_all(&directory).unwrap();
    });
}
