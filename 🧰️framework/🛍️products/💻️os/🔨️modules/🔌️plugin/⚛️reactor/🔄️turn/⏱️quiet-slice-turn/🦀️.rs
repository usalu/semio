//! ⏱️ Quiet slice of the reactor turn: the one rule that decides how long a turn keeps stepping work that moves nothing the host must see. See [`super`].

/// ⏳️ Executing microseconds one turn may spend on back-to-back steps without host-bound output; one selection took 10 048 one-step turns.
#[doc(hidden)]
pub const QUIET_TURN_SLICE_US:u64=8_000;

/// ⏱️ Whether a turn may take one more quiet step: no host-bound output was added, nothing asks the turn to yield and the executing clock, which is `None` once it was lost, is still inside [`QUIET_TURN_SLICE_US`].
///
/// 🔗️ Shared by the typed-operation, restored-document-load and command-exchange loops of the turn, so every quiet loop closes on the same three signals.
#[doc(hidden)]
pub fn quiet_slice_open(host_bound_grew:bool,yielding:bool,executing_us:Option<u64>)->bool{!host_bound_grew&&!yielding&&executing_us.is_some_and(|us|us<QUIET_TURN_SLICE_US)}

/// 🖱️ Whether the receiving turn may take one more retained intent step: the last step moved work (fuel or retained stock), the intent produced no output the host must see, and the quiet slice is still open.
///
/// 🔗️ The intent route repeats exactly like command ingress does, so a pressed control settles in about the turns of the same palette command instead of one retained step per host turn (873 to 900 turns measured).
#[doc(hidden)]
pub fn intent_step_repeats(progressed:bool,output_collected:bool,yielding:bool,executing_us:Option<u64>)->bool{progressed&&!output_collected&&quiet_slice_open(false,yielding,executing_us)}

/// 📦️ The executing microseconds a funded archive pump may repeat within one turn: the quiet slice, or the shared nested-step share of what the turn has left, so a seconds-long interpreted turn repeats the several caller events one cleanup job admission and ladder pass need instead of spending one host round trip per event.
#[doc(hidden)]
pub fn archive_maintenance_slice_us(turn_remaining_us: u64) -> u64 {
    semio_framework_trace::scaled_step_budget_us(QUIET_TURN_SLICE_US, turn_remaining_us)
}

/// 📦️ Repeats a funded archive pump within a turn while the original execution clock is usable, on command turns as well as idle ones: the host's own status poll of the load is a command turn.
#[doc(hidden)]
pub fn archive_maintenance_slice_open<E>(
    cancelled: bool, yielding: bool, started_us: Option<u64>, current_us: Option<u64>, slice_us: u64,
    funded: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    let elapsed = current_us.zip(started_us).and_then(|(now, start)| now.checked_sub(start));
    if cancelled || yielding || !elapsed.is_some_and(|us| us < slice_us) {
        return Ok(false);
    }
    funded()
}

/// 🚰️ Whether the turn pumps live cleanup again after `pump` pumps: never past `limit` however long the turn lasts; within it the first always runs, a waiting command or a pressured instance keeps pumping, and a funded archive load repeats while its execution slice is open.
#[doc(hidden)]
pub fn live_cleanup_pump_open<E>(
    pump: usize, limit: usize, urgent: bool, cancelled: bool, yielding: bool, started_us: Option<u64>, current_us: Option<u64>, slice_us: u64,
    funded: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    if pump >= limit {
        return Ok(false);
    }
    if pump == 0 || urgent {
        return Ok(true);
    }
    archive_maintenance_slice_open(cancelled, yielding, started_us, current_us, slice_us, funded)
}

#[derive(Clone, Copy)]
#[doc(hidden)]
pub enum OpeningPacing {
    Interactive,
    Metered,
}

/// 🚪️ A pending opening can step again after paid progress inside its execution regime.
#[doc(hidden)]
pub fn opening_slice_open(pacing: OpeningPacing, ready: bool, progressed: bool, cancelled: bool, yielding: bool, executing_us: Option<u64>) -> bool {
    if ready || !progressed || cancelled || yielding {
        return false;
    }
    match pacing {
        OpeningPacing::Interactive => quiet_slice_open(false, false, executing_us),
        OpeningPacing::Metered => executing_us.is_some_and(|us| !semio_framework_trace::guest_lifecycle_turn_contract_violated(us)),
    }
}
