import { build as actions } from "./parametric-actions-stage";
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("tick anchor drift: "+a);return s.replace(a,b)}
export function build(){
 const map=actions(), item=[...map].find(([p])=>p.endsWith("🎮️commands/🦀️.rs"))!, window=[...map].find(([p])=>p.endsWith("📈️results/🦀️.rs"))!;
 let c=item[1].after;
 c=one(c,'pub const ADVANCE_PARAMETRIC_RUN_ACTION_ID: &str = "advance-parametric-run";','pub const ADVANCE_PARAMETRIC_RUN_ACTION_ID: &str = "advance-parametric-run";\npub const TICK_PARAMETRIC_RUN_ACTION_ID: &str = "tick-parametric-run";');
 c=one(c,"    ADVANCE_PARAMETRIC_RUN_ACTION_ID,\n    CANCEL_PARAMETRIC_RUNS_ACTION_ID,","    ADVANCE_PARAMETRIC_RUN_ACTION_ID,\n    TICK_PARAMETRIC_RUN_ACTION_ID,\n    CANCEL_PARAMETRIC_RUNS_ACTION_ID,");
 c=one(c,'    #[dsl(key = "cancel-parametric-runs")]','    #[dsl(key = "tick-parametric-run")]\n    TickParametricRun,\n    #[dsl(key = "cancel-parametric-runs")]');
 c=one(c,"            Self::AdvanceParametricRun { .. } => ADVANCE_PARAMETRIC_RUN_ACTION_ID,","            Self::AdvanceParametricRun { .. } => ADVANCE_PARAMETRIC_RUN_ACTION_ID,\n            Self::TickParametricRun => TICK_PARAMETRIC_RUN_ACTION_ID,");
 c=one(c,"            super::CANCEL_PARAMETRIC_RUNS_ACTION_ID => Command::CancelParametricRuns",`            super::TICK_PARAMETRIC_RUN_ACTION_ID => return Err(super::refusal("energy.parametric.tick-internal", "The parametric tick is internal.", "Der Parameterlauf-Takt ist intern.")),
            super::CANCEL_PARAMETRIC_RUNS_ACTION_ID => Command::CancelParametricRuns`);
 c += `
#[cfg(test)]
mod parametric_tick_authority_law {
    use super::*;
    use protocol::OpBinary;
    #[test]
    fn public_action_refuses_but_runtime_command_round_trips() {
        let error = args_bridge::command_from_action(TICK_PARAMETRIC_RUN_ACTION_ID, None).expect_err("untrusted action must be refused");
        assert_eq!(error.code.0, "energy.parametric.tick-internal");
        let wire = EnergyModelEditorCommand::TickParametricRun.encode_op().expect("typed runtime command encodes");
        assert_eq!(EnergyModelEditorCommand::decode_op(&wire).expect("runtime command decodes"), EnergyModelEditorCommand::TickParametricRun);
    }
}
`;
 item[1].after=c;
 let w=window[1].after;
 w=one(w,'        action(editor_commands::CANCEL_PARAMETRIC_RUNS_ACTION_ID',`        ActionDefinition { in_palette: false, ..action(editor_commands::TICK_PARAMETRIC_RUN_ACTION_ID, "Parametric run tick", "Parameterlauf-Takt", ("Advances a runtime-owned queue.", "Schaltet eine laufzeiteigene Folge weiter."), Vec::new()) },
        action(editor_commands::CANCEL_PARAMETRIC_RUNS_ACTION_ID`);
 window[1].after=w;
 return map
}
if(import.meta.main)console.log(JSON.stringify({files:build().size}));
