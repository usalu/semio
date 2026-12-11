# Frame Grant Compile Fix

The ProgramBridge frame test reads the original loan from the shared grant fixture, supplies it to `TurnGrant`, and checks the decoded retained input and loan fields alongside the resource override. The focused native build will be rerun by the parent task.
