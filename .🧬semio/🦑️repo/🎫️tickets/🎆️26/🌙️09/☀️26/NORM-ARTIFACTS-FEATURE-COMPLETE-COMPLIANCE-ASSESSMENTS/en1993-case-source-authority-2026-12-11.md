# EN 1993 case mutation source authority

The real native pack run `20261211T011052428Z-26014-lrz2s6` first failed the `MutationLeaf` authority check for all seven case leaves. Their descriptors named `🏛️en1993` although their real source owners are under `🔩️en1993`; the fourteen subsequent missing-trait diagnostics cascaded from those seven failed derives. Only the seven `owner` strings changed. The mutation kinds, payloads and serialized tags 145–151 remain unchanged.

An independent SQLite check found seven mismatches before and zero afterwards, and confirmed all seven tags remain unique and unchanged. The seven committed case mutation fixtures and their inverses passed all 14 independent oracle handlers (run `20261211T022951377Z-99776-5ab48u`). `repo limits --strict` accepts the general-cases manifest. No native compile was started; the original verifier must be retried to prove compiler success and reveal any further errors.
