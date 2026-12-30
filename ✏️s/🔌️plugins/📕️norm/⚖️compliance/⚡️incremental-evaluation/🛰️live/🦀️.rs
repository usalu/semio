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

/// 🎯️ Routes one editor family to its inference crate's owned selected-session pool.
#[macro_export]
macro_rules! norm_evaluation_family {
    ($family:ty, $inferences:ident) => {
        impl $crate::NormEvaluationFamily for $family {
            type Selection = $inferences::live::OwnedSelection;
            fn admit_owned_selection(owner: &str, source: $crate::incremental_evaluation::EvaluationSource, selected: ::std::option::Option<::std::vec::Vec<::std::string::String>>, token: &$crate::incremental_evaluation::CancelToken, current: &dyn Fn() -> bool) -> ::std::result::Result<Self::Selection, (&'static str, ::std::option::Option<::std::vec::Vec<::std::string::String>>)> {
                $inferences::live::admit_selected_owned(owner, source, selected, token, current)
            }
            fn reserve_window(window: &str, source: $crate::incremental_evaluation::EvaluationSource, selected: ::std::option::Option<::std::vec::Vec<::std::string::String>>, current: &dyn Fn() -> bool) -> ::std::result::Result<$crate::incremental_evaluation::SelectionReservation, ($crate::incremental_evaluation::ReservationPoll, ::std::option::Option<::std::vec::Vec<::std::string::String>>)> {
                $inferences::live::reserve_window(window, source, selected, current)
            }
            fn poll_window(window: &str, reservation: &mut $crate::incremental_evaluation::SelectionReservation, cancelled: bool) -> $crate::incremental_evaluation::ReservationPoll {
                $inferences::live::poll_window(window, reservation, cancelled)
            }
            fn candidate_window(window: &str, reservation: &mut $crate::incremental_evaluation::SelectionReservation, expected: &str, cancelled: bool, current: &dyn Fn() -> bool) -> $crate::incremental_evaluation::CandidatePoll {
                $inferences::live::candidate_window(window, reservation, expected, cancelled, current)
            }
            fn handoff_window<P>(window: &str, reservation: &mut $crate::incremental_evaluation::SelectionReservation, pending: &$crate::incremental_evaluation::PendingSelectedUnit, producer: P, cancelled: bool, current: &dyn Fn() -> bool, transfer: impl FnOnce(P) -> ::std::result::Result<::std::vec::Vec<$crate::CheckResult>, P>) -> $crate::incremental_evaluation::Handoff<P> {
                $inferences::live::handoff_window(window, reservation, pending, producer, cancelled, current, transfer)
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

            /// 🎒️ The family-owned selected run, with its concrete source retained inline.
            pub type OwnedSelection = $crate::incremental_evaluation::OwnedSharedSelectedSession<$source>;

            fn pool() -> &'static $crate::incremental_evaluation::SessionPool<$source> {
                static POOL: ::std::sync::OnceLock<$crate::incremental_evaluation::SessionPool<$source>> = ::std::sync::OnceLock::new();
                POOL.get_or_init($crate::incremental_evaluation::SessionPool::new)
            }

            pub fn reserve_window(window: &str, source: $crate::incremental_evaluation::EvaluationSource, selected: ::std::option::Option<::std::vec::Vec<::std::string::String>>, current: &dyn Fn() -> bool) -> ::std::result::Result<$crate::incremental_evaluation::SelectionReservation, ($crate::incremental_evaluation::ReservationPoll, ::std::option::Option<::std::vec::Vec<::std::string::String>>)> {
                pool().reserve_window(window, source, selected, current)
            }

            pub fn poll_window(window: &str, reservation: &mut $crate::incremental_evaluation::SelectionReservation, cancelled: bool) -> $crate::incremental_evaluation::ReservationPoll {
                pool().poll_window(window, reservation, cancelled)
            }

            pub fn candidate_window(window: &str, reservation: &mut $crate::incremental_evaluation::SelectionReservation, expected: &str, cancelled: bool, current: &dyn Fn() -> bool) -> $crate::incremental_evaluation::CandidatePoll {
                pool().candidate_window(window, reservation, expected, cancelled, current)
            }

            pub fn handoff_window<P>(window: &str, reservation: &mut $crate::incremental_evaluation::SelectionReservation, pending: &$crate::incremental_evaluation::PendingSelectedUnit, producer: P, cancelled: bool, current: &dyn Fn() -> bool, transfer: impl FnOnce(P) -> ::std::result::Result<::std::vec::Vec<$crate::CheckResult>, P>) -> $crate::incremental_evaluation::Handoff<P> {
                pool().handoff_window(window, reservation, pending, producer, cancelled, current, transfer)
            }

            /// 🧾️ Reads the selected handoff revision for the exact mounted report.
            pub fn selected_revision(request: &$crate::incremental_evaluation::LiveRequest, report: &$crate::CheckReport) -> ::std::option::Option<u64> {
                pool().selected_revision(request, report)
            }

            fn session(request: &$crate::incremental_evaluation::LiveRequest) -> ::std::sync::Arc<$crate::incremental_evaluation::SharedEvaluation<$source>> {
                pool().session_of(request.owner(), <$document as ::std::default::Default>::default)
            }

            /// 🎟️ Admits owned command IDs only to an existing owner with the exact committed source.
            pub fn admit_selected_owned(owner: &str, source: $crate::incremental_evaluation::EvaluationSource, selected: ::std::option::Option<::std::vec::Vec<::std::string::String>>, token: &$crate::incremental_evaluation::CancelToken, current: &dyn Fn() -> bool) -> ::std::result::Result<$crate::incremental_evaluation::OwnedSharedSelectedSession<$source>, (&'static str, ::std::option::Option<::std::vec::Vec<::std::string::String>>)> {
                match pool().peek(owner) {
                    Some(session) => session.admit_selected_owned(source, selected, token, current),
                    None => Err(("evaluation-document-stale", selected)),
                }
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

            /// 🧪️ Observes a single memo for the exact committed window and Store source.
            #[cfg(feature = "test-support")]
            pub fn test_memo(window: &str, source: $crate::incremental_evaluation::EvaluationSource, id: &str) -> ::std::option::Option<(u64, u64, ::std::vec::Vec<$crate::CheckResult>)> {
                pool().peek(&format!("window:{window}")).and_then(|session| session.test_memo(source, id))
            }

            /// 🖼️ Paint path that never freezes the editor: starts the background catch-up of the owner, waits at most `budget` for it (polling every 100 µs, so a unit that settles in a few hundred µs does not wait a whole millisecond) and returns the report as it stands plus whether it is the full evaluation (`false` while slow units are still running; `progress(owner)` then tells how far, `cancel(owner)` or the next edit supersedes them). A cancelled `request` token stops the wait.
            pub fn responsive(document: &$document, budget: ::std::time::Duration, request: &$crate::incremental_evaluation::LiveRequest) -> (::std::sync::Arc<$crate::CheckReport>, bool) {
                let session = session(request);
                let source = request.source();
                if cfg!(target_arch = "wasm32") {
                    if session.step_background_from_source(document, budget, source).is_err() { return ::std::default::Default::default(); }
                    session.defer_unsettled();
                } else if let ::std::option::Option::Some(worker) = match source {
                    Some(source) => match session.background_from_source(document, source) { Ok(worker) => worker, Err(_) => return ::std::default::Default::default() },
                    None => session.background(document),
                } {
                    let deadline = ::std::time::Instant::now() + budget;
                    while !worker.is_finished() && !request.token().is_cancelled() && ::std::time::Instant::now() < deadline {
                        ::std::thread::sleep(::std::time::Duration::from_micros(100));
                    }
                }
                match source {
                    Some(source) => session.report_from_source(source).unwrap_or_default(),
                    None => (session.report_now(), session.settled()),
                }
            }

            pub fn settled(owner: &str) -> bool {
                pool().peek(owner).is_none_or(|session| session.settled())
            }

            pub fn progress(owner: &str) -> $crate::incremental_evaluation::EvalProgress {
                pool().peek(owner).map_or_else(::std::default::Default::default, |session| session.progress_for_paint())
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
