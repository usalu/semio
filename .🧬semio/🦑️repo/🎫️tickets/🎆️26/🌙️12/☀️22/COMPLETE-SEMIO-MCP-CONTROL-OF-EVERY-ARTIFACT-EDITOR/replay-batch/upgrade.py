import sys,pathlib
def sub(t,old,new,count=1):
    assert t.count(old)==count,(old[:60],t.count(old)); return t.replace(old,new)
OLD_DOC='''    /// 🎡️ Takes replay turns while each moves something and the step's own cancellation, deadline, fuel and grant still admit
    /// one more; every turn charges the same context, so the step's receipt is the sum of its turns. Law:
    /// `a_job_step_takes_many_turns_and_replays_the_same_store`.'''
NEW_DOC='''    /// 🎡️ Takes replay turns while each moves something and the step's own cancellation, deadline, fuel and grant still admit
    /// one more, and no longer than [`ARTIFACT_STORE_REPLAY_STEP_SLICE_US`] of the step clock, read fresh after every turn
    /// because the strided reading can lag by thousands of calls; every turn charges the same context, so the step's receipt
    /// is the sum of its turns. Laws: `a_job_step_takes_many_turns_and_replays_the_same_store`,
    /// `a_job_step_ends_at_its_time_slice_and_every_step_shows_progress`.'''
OLD_BODY='''        for _ in 1..self.turns_per_step {
            let before'''
NEW_BODY='''        let clock = cx.clock_source();
        let started = clock();
        for _ in 1..self.turns_per_step {
            let before'''
OLD_END='''(cx.retained_progress(), cx.original_work_units_spent()) == before {
                return turn;'''
NEW_END='''(cx.retained_progress(), cx.original_work_units_spent()) == before || !started.zip(clock()).is_some_and(|(from, now)| now.saturating_sub(from) < ARTIFACT_STORE_REPLAY_STEP_SLICE_US) {
                return turn;'''
OLD_CONST='pub const ARTIFACT_STORE_REPLAY_TURNS_PER_STEP: usize = 256;\n'
NEW_CONST='''pub const ARTIFACT_STORE_REPLAY_TURNS_PER_STEP: usize = 256;
/// ⏱️ The longest a job step goes on taking turns: half the interactive step ceiling, whose sustained breach quarantines
/// the worker session, so a batch ends by itself long before and cancellation and progress are answered between steps.
pub const ARTIFACT_STORE_REPLAY_STEP_SLICE_US: u64 = semio_framework_job::INTERACTIVE_STEP_CEILING_US / 2;
'''
LAW_ANCHOR='''#[semio_framework_async_macros::async_test]
async fn supersession_replacement_and_withdrawal_are_folded_into_the_replay() {'''
LAW='''static TICKING_CLOCK_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn ticking_clock() -> Option<u64> {
    Some(TICKING_CLOCK_US.fetch_add(100, std::sync::atomic::Ordering::SeqCst))
}

#[semio_framework_async_macros::async_test]
async fn a_job_step_ends_at_its_time_slice_and_every_step_shows_progress() {
    let source = source("replay-slice-law", 24, &[]).await;
    let mut init = initializer(envelope(&source).await);
    init.turns_per_step = semio_os_store_initialization_replay::ARTIFACT_STORE_REPLAY_TURNS_PER_STEP;
    let mut original = ReplayOriginal::with_clock(ticking_clock);
    let slice = semio_os_store_initialization_replay::ARTIFACT_STORE_REPLAY_STEP_SLICE_US;
    let (mut folded, mut most_folded, mut moving_steps) = (0, 0, 0);
    for step in 0.. {
        assert!(step < 100_000, "the replay finishes, stuck at {:?}", init.phase);
        let before = TICKING_CLOCK_US.load(std::sync::atomic::Ordering::SeqCst);
        let (outcome, _, _) = turn(&mut init, &mut original, WIDE);
        let elapsed = TICKING_CLOCK_US.load(std::sync::atomic::Ordering::SeqCst) - before;
        assert!(elapsed <= 2 * slice, "a step ends once its slice passed: {elapsed} us");
        let now = ArtifactStoreInitializationAuthority::progress(&init).0;
        most_folded = most_folded.max(now - folded);
        moving_steps += u64::from(now > folded);
        folded = now;
        if outcome == Outcome::Complete {
            break;
        }
    }
    assert_eq!(folded, source.operations as u64);
    assert!(most_folded < folded && moving_steps > 2, "progress moves step by step: {most_folded} of {folded} at once, {moving_steps} moving steps");
    let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("store");
    retire_store(&mut candidate);
    drop(candidate);
    close_initializer(&mut init, &mut original);
}

'''
CLOCK_OLD='||Some(1),u64::MAX,1<<24)),decoder'
def upgrade(main,law):
    if 'ARTIFACT_STORE_REPLAY_STEP_SLICE_US' not in main:
        main=sub(main,OLD_DOC,NEW_DOC); main=sub(main,OLD_BODY,NEW_BODY); main=sub(main,OLD_END,NEW_END); main=sub(main,OLD_CONST,NEW_CONST)
    if 'a_job_step_ends_at_its_time_slice' not in law:
        law=sub(law,LAW_ANCHOR,LAW+LAW_ANCHOR)
        i=law.index(' fn with_stock(operation'); j=law.index(CLOCK_OLD,i)
        start=law[:i]; line=law[i:law.index('\n',i)]
        renamed=line.replace(' fn with_stock(operation:OperationId,generation:Generation,items:usize)->Self{',' fn with_stock_on(operation:OperationId,generation:Generation,items:usize,clock:fn()->Option<u64>)->Self{').replace('||Some(1),u64::MAX,1<<24)),decoder','clock,u64::MAX,1<<24)),decoder')
        extra=' fn with_stock(operation:OperationId,generation:Generation,items:usize)->Self{Self::with_stock_on(operation,generation,items,||Some(1))}\n fn with_clock(clock:fn()->Option<u64>)->Self{Self::with_stock_on(OperationId(7),Generation(3),1<<24,clock)}\n'
        law=start+extra+renamed+law[i+len(line):]
    return main,law
