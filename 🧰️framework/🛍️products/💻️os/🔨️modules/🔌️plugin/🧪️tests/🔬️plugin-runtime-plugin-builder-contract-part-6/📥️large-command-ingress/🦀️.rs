/// 🐘️ LAW: a command reaches its terminal ingress status in turns proportional to its pages plus its mebibytes, the first one of a session and the last of a long import alike.
///
/// 🪙️ The host cuts a photo into chunk commands of about 44 KiB (a 38 MB photo is 1 600 of them; the fixture caller's one lifetime stock of items carries the 60 sent here); one command is capped at 8 MiB. The law prints what the turns after the last page spent, so a starved step names its axis.
#[semio_framework_async_macros::async_test]
async fn a_photo_sized_command_reaches_its_terminal_status_in_bounded_turns() {
    let mut host=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original ingress fixture native host admission");let result=async{
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let instance = 4_041;
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance, 8, "command-photo".into())], &mut host).await.lifecycle_receipt.expect("Captured receipt");
    let semio_framework::kernel::ActorInstanceLifecycleReceipt::Captured { lifetime, .. } = captured else { panic!("open must emit Captured") };
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    let mut owned = Vec::new();
    let rows=[1<<20,1<<20,7<<20].into_iter().chain(std::iter::repeat_n(44_usize<<10,60)).chain([1<<20]);
    for (index, bytes) in rows.enumerate() {
        owned.push(host.host_turn(|cx| Ok(cx.decoder_owned_bytes())).expect("decoder reading turn"));
        let shown=index<4||index%100==0;
        if shown{eprintln!("large command decoder owned before row {index}: {}", owned[index]);}
        let seq = 2_048 + index as u64;
        let mut pages = command_ingress_pages_of(instance, seq, &protocol::AppCommand::CommandText { seq, line: "p".repeat(bytes) }).await.into_iter();
        let declared = pages.len();
        let ceiling = declared + 8 * (bytes >> 20) + 256;
        let mut carried = pages.next();
        let (mut turns, mut after, mut released, mut largest) = (0_usize, 0_usize, 0_usize, 0_usize);
        loop {
            let last = pages.len() == 0;
            let result = reactor_native_command_poll(&runtime, turn_state.as_ref(), &mut None, &mut carried, &mut host).await;
            turns += 1;
            released += result.retained_receipt.spent.released_bytes;
            largest = largest.max(result.retained_receipt.spent.released_bytes);
            match result.command_ingress {
                semio_framework::kernel::CommandIngressStatus::CommandComplete(_) | semio_framework::kernel::CommandIngressStatus::Fault { .. } => break,
                semio_framework::kernel::CommandIngressStatus::PageAccepted(_) => carried = pages.next(),
                _ => {}
            }
            if last && carried.is_none() {
                after += 1;
                if shown && after.is_power_of_two() {
                    eprintln!("large command {bytes} B row={index} after={after} spent={:?} work={}", result.retained_receipt.spent, result.retained_receipt.work_units_spent);
                }
            }
            if turns > ceiling {
                eprintln!("large command stuck at row {index}: status={:?} {}\n{}", result.command_ingress, semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text());
            }
            assert!(turns <= ceiling, "command {index} of {bytes} bytes and {declared} pages is still pending after {turns} turns ({after} after its last page), released {released} bytes in all, {largest} at most in one turn; last turn spent {:?}", result.retained_receipt.spent);
        }
        if shown{eprintln!("large command {bytes} B row={index} pages={declared} turns={turns} after={after} released={released} largest={largest}");}
    }
    let settled = host.host_turn(|cx| Ok(cx.decoder_owned_bytes())).expect("decoder reading turn");
    assert!(settled <= owned[1] + (1 << 20), "the decoder ledger grew with the commands it served: {owned:?} then {settled}");
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 9, &mut host).await;
    }.await;host.retire_host().expect("original ingress fixture paid native host retirement");result
}

/// 🪫️ LAW: a command whose Source can no longer fund its decode ends with the typed stall fault instead of answering `more-work` forever.
///
/// 🧪️ The fixture caller's one lifetime stock of items runs out after some chunk commands. Its turn state, runtime and host are leaked: an exhausted stock funds no retirement either.
#[semio_framework_async_macros::async_test]
async fn an_unfundable_command_ends_with_the_typed_stall_fault() {
    use semio_plugin_reactor_lifecycle::command_stall::{set_command_idle_turn_limit, COMMAND_STALLED_FAULT_CODE};
    let mut host=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original ingress fixture native host admission");
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = Box::pin(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let instance = 4_042;
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance, 8, "command-starved".into())], &mut host).await.lifecycle_receipt.expect("Captured receipt");
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    set_command_idle_turn_limit(64);
    let mut refused = None;
    for index in 0..1_600_u64 {
        let seq = 4_096 + index;
        let mut pages = command_ingress_pages_of(instance, seq, &protocol::AppCommand::CommandText { seq, line: "p".repeat(44 << 10) }).await.into_iter();
        let ceiling = pages.len() + 256;
        let mut carried = pages.next();
        let mut turns = 0_usize;
        let status = loop {
            let result = reactor_native_command_poll(&runtime, turn_state.as_ref(), &mut None, &mut carried, &mut host).await;
            turns += 1;
            match result.command_ingress {
                semio_framework::kernel::CommandIngressStatus::PageAccepted(_) => carried = pages.next(),
                status @ (semio_framework::kernel::CommandIngressStatus::CommandComplete(_) | semio_framework::kernel::CommandIngressStatus::Fault { .. }) => break status,
                _ => {}
            }
            assert!(turns <= ceiling, "command {index} is still pending after {turns} turns: {}", semio_framework_job::StepLedger::silent_gate_text());
        };
        if let semio_framework::kernel::CommandIngressStatus::Fault { fault, .. } = status {
            refused = Some((index, fault));
            break;
        }
    }
    set_command_idle_turn_limit(semio_plugin_reactor_lifecycle::command_stall::COMMAND_IDLE_TURN_LIMIT);
    let (index, fault) = refused.expect("the fixture stock runs out within the photo's chunks");
    eprintln!("large command refused at chunk {index}: {}", String::from_utf8_lossy(&fault));
    assert_eq!(fault, COMMAND_STALLED_FAULT_CODE.as_bytes());
    std::mem::forget(turn_state);
    std::mem::forget(runtime);
    std::mem::forget(host);
}
