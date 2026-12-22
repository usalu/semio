//! 🪞️ The WGPU executor on a real `ShellState`, driven by the cases the React executor runs too.

use super::*;
use semio_os_shell::ShellCommand;

#[test]
fn agent_commands_move_the_wgpu_chrome_as_the_shared_cases_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../🖥️shell/🧪️tests/🧫️executor-cases/🔣️.json")).expect("the shared cases are JSON");
    let mut shell = ShellState::new(Vec::new(), String::new(), Locale::En, Terminology::Native);
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("case name");
        let command: ShellCommand = serde_json::from_value(case["command"].clone()).expect(name);
        let mut pointer_ctx = PointerCtx::of(&mut shell);
        let outcome = semio_framework_async::block_on(pointer_ctx.as_frame_pumps().execute_agent_shell_command(command));
        let fault = outcome.err().map(|fault| fault.split(':').next().unwrap_or_default().to_string());
        assert_eq!(fault.as_deref(), case["fault"].as_str(), "{name}");
        let observed = serde_json::to_value(pointer_ctx.as_frame_pumps().observed_shell_state()).expect("shell state serializes");
        for (pointer, expected) in case["expect"].as_object().into_iter().flatten() {
            assert_eq!(observed.pointer(pointer), Some(expected), "{name} {pointer}");
        }
    }
}
