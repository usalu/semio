# Descriptor Emitter Memory Diagnostic

The Office iteration log does not report a Rust source diagnostic for the descriptor emitter. Its first causal refusal is the compiler broker's physical-memory hold: the primary native binary was predicted at 4096 MB, the guard required a 2458 MB margin, and the sampled host stayed near 5100–5400 MB available. After 2705 seconds the broker's 45-minute queue limit expired; the later wrapper message reported a zero parent allowance and exit 75, followed by the descriptor-prerequisite error.

The current native binary entry is a small executor bridge into the descriptor library. No descriptor source defect or measured smaller final-link peak was established. The 4096 MB cold estimate is the authored native-final ceiling, and bypassing the headroom guard would be unsupported. The descriptor library had built before the stalled binary unit. No source was changed and no Office build was restarted.

Focused verification: the existing physical admission suite passed all six tests, including its independent Python oracle and the checks that linked primary native binaries cannot bypass insufficient physical room. `repo limits` reported no measured over-limit descriptor unit.
