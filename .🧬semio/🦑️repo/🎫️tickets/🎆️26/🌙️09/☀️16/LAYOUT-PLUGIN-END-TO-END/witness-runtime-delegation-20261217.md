# Witness runtime delegation

Run 23 reported six missing typed-operation witness functions in the reactor control-response path. The lifecycle operations exist on MembersCtx: they validate the exact instance, operation, admission generation, page token and request, and use the original turn context for paid acknowledgment and retirement. The runtime now forwards those exact fields through the existing instance registry authority to the corresponding PluginApp operations. No acknowledgment is fabricated and no lifecycle or admission check is relaxed.

PluginApp trait and mounted-instance forwarding were restored separately by the collaborating agent; all six live signatures were checked against the runtime delegates. The existing witness control-response and neutral cancellation corpus cover the intended lifecycle; no Rust build or test was run for this delegation.
