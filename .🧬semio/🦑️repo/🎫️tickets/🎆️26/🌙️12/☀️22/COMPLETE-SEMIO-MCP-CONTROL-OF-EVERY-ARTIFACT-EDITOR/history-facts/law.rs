/// 🔢️ The facts of a history (edit records plus transitions) grow with every committed change, undo and redo included, and are the
/// same after a reopen and for a store opened from its load window.
mod history_facts_laws {
    use super::*;
    use semio_os_store_text_io::text_format::load_window;

    async fn author(store: &mut HeadStore, command: ArtifactCommand<DemoMutation>, seen: &mut u64) {
        fixture_author(store, command).await.expect("the command applies");
        let facts = store.history_facts();
        assert!(facts > *seen, "facts {facts} did not grow past {seen}");
        assert_eq!(facts, (store.envelope().vcs.edits.len() + store.envelope().transitions.len()) as u64 + { let (edits, transitions) = store.history_omitted(); edits + transitions });
        *seen = facts;
    }

    #[semio_framework_async_macros::async_test]
    async fn facts_grow_with_every_change_and_survive_reopen_and_window() {
        let mut store = demo_store("history-facts", Some(0)).await;
        let apply = || ArtifactCommand::Apply { mutations: vec![add(1)], transaction: None };
        let mut seen = 0;
        for command in [apply(), apply(), apply(), ArtifactCommand::Undo, ArtifactCommand::Redo, ArtifactCommand::Undo, apply()] {
            author(&mut store, command, &mut seen).await;
        }
        let actor = store.local_actor_id().clone();
        let files = store.snapshot_pack().await.expect("the pair saves");
        let whole = opened(&files.pack, &files.spr, actor.clone()).await;
        assert_eq!((whole.history_facts(), whole.history_omitted()), (seen, (0, 0)));
        let (window, _) = load_window(&files.spr).await.expect("a history without redo has a window");
        let (mut windowed, _) = window_load_laws::opened_window(&files.pack, &window, actor).await.expect("the window opens");
        assert_eq!(windowed.history_facts(), seen);
        author(&mut windowed, apply(), &mut seen).await;
    }
}
