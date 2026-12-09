//! 🛰️ Live evaluation: the retained `SharedEvaluation` of one artifact, declared once next to its evaluator and read by editor and viewer alike.

/// 🔦 Declares a unit source that folds the whole document into one unit running `$evaluate`; the fallback for families without per-entity check units.
#[macro_export]
macro_rules! live_fold_source {
    ($source:ident, $document:ty, $evaluate:path) => {
        pub struct $source;

        impl $crate::incremental_evaluation::UnitSource for $source {
            type Document = $document;

            fn units(_document: &$document) -> ::std::vec::Vec<$crate::incremental_evaluation::CheckUnit<$document>> {
                ::std::vec![$crate::incremental_evaluation::CheckUnit::new(
                    $crate::incremental_evaluation::UnitId::new("document", "all"),
                    ::std::vec::Vec::new(),
                    $crate::incremental_evaluation::ReadSet::new(["*"]),
                    $crate::incremental_evaluation::CostTier::T2,
                    |document: &$document| $evaluate(document).checks,
                )]
            }
        }
    };
}

/// 🛰️ Declares `mod $module` with the retained sessions of one artifact, one per owner (the framework window id of a [`LiveRequest`](crate::incremental_evaluation::LiveRequest)): `report(&Document, &LiveRequest)` settles exactly the given document incrementally and never through a manual evaluate step and returns the retained report as one shared `Arc` (no copy per paint or tick), `progress(owner)` reads the latest run of that owner for the transient lane, `cancel(owner)` supersedes the run in flight of that owner alone and `retire(owner)` drops the session of a closed window.
#[macro_export]
macro_rules! live_report {
    ($vis:vis mod $module:ident($document:ty) = $source:ty) => {
        $vis mod $module {
            use super::*;

            fn pool() -> &'static $crate::incremental_evaluation::SessionPool<$source> {
                static POOL: ::std::sync::OnceLock<$crate::incremental_evaluation::SessionPool<$source>> = ::std::sync::OnceLock::new();
                POOL.get_or_init($crate::incremental_evaluation::SessionPool::new)
            }

            fn session(request: &$crate::incremental_evaluation::LiveRequest) -> ::std::sync::Arc<$crate::incremental_evaluation::SharedEvaluation<$source>> {
                pool().session_of(request.owner(), <$document as ::std::default::Default>::default)
            }

            /// 🛑️ The report of `document` for the owner of `request` under the request's own token: cancelling it stops the settle and leaves the report partial; the live cancel of the owner never reaches it.
            pub fn report(document: &$document, request: &$crate::incremental_evaluation::LiveRequest) -> ::std::sync::Arc<$crate::CheckReport> {
                session(request).report_for(document, request.token())
            }

            /// 🧵️ Non-blocking catch-up: cheap units settle at once, slow (T2) units run on a worker thread; `None` when the owner's session is already settled on `document`.
            pub fn spawn(document: &$document, request: &$crate::incremental_evaluation::LiveRequest) -> ::std::option::Option<$crate::incremental_evaluation::Worker> {
                session(request).background(document)
            }

            /// 👀️ The report of `owner` as it stands (partially settled while a worker runs; empty for an owner that never painted); read `settled(owner)` to know when it is the full evaluation.
            pub fn report_now(owner: &str) -> ::std::sync::Arc<$crate::CheckReport> {
                pool().peek(owner).map_or_else(::std::default::Default::default, |session| session.report_now())
            }

            /// 🖼️ Paint path that never freezes the editor: starts the background catch-up of the owner, waits at most `budget` for it (polling every 100 µs, so a unit that settles in a few hundred µs does not wait a whole millisecond) and returns the report as it stands plus whether it is the full evaluation (`false` while slow units are still running; `progress(owner)` then tells how far, `cancel(owner)` or the next edit supersedes them). A cancelled `request` token stops the wait.
            pub fn responsive(document: &$document, budget: ::std::time::Duration, request: &$crate::incremental_evaluation::LiveRequest) -> (::std::sync::Arc<$crate::CheckReport>, bool) {
                let session = session(request);
                if cfg!(target_arch = "wasm32") {
                    session.step_background(document, budget);
                } else if let ::std::option::Option::Some(worker) = session.background(document) {
                    let deadline = ::std::time::Instant::now() + budget;
                    while !worker.is_finished() && !request.token().is_cancelled() && ::std::time::Instant::now() < deadline {
                        ::std::thread::sleep(::std::time::Duration::from_micros(100));
                    }
                }
                (session.report_now(), session.settled())
            }

            pub fn settled(owner: &str) -> bool {
                pool().peek(owner).is_none_or(|session| session.settled())
            }

            pub fn progress(owner: &str) -> $crate::incremental_evaluation::EvalProgress {
                pool().peek(owner).map_or_else(::std::default::Default::default, |session| session.progress())
            }

            pub fn cancel(owner: &str) {
                pool().cancel(owner)
            }

            pub fn retire(owner: &str) {
                pool().retire(owner)
            }
        }
    };
}
