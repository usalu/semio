/// 🛡️ LAW: the original one-item commit applies the batch path's merge policy to its diff messages: a `Fatal` message refuses under every policy, an `Error` under `Normal` and `Vigilant` only, a `Warning` under `Vigilant` only, and no message never refuses; the refusal carries the messages so the typed fault can name the diff's own code and text.
#[test]
fn a_diff_message_the_merge_policy_rejects_refuses_the_commit_with_its_messages() {
    use semio_framework_diagnostic::Severity;
    use semio_os_spr::MergePolicy;
    let row = |level, code: &str| semio_os_spr::MutationMessage { level, code: code.to_owned().into(), message: format!("{code} text"), target: vec!["steel".into()], op_index: Some(0) };
    for (level, lenient, normal, vigilant) in [(Severity::Fatal, true, true, true), (Severity::Error, false, true, true), (Severity::Warning, false, false, true), (Severity::Info, false, false, false)] {
        for (policy, expected) in [(MergePolicy::LaissezFaire, lenient), (MergePolicy::Normal, normal), (MergePolicy::Vigilant, vigilant)] {
            let refusal = semio_os_store_one_item_publication::diagnostics::policy_rejection(policy, &[row(Severity::Info, "mutation.note"), row(level, "mutation.invariant")]);
            assert_eq!(refusal.is_some(), expected, "{level:?} under {policy:?}");
            if let Some(semio_os_vcs::VcsError::Rejected { messages, .. }) = refusal { assert!(messages.iter().any(|message| &*message.code.0 == "mutation.invariant")); }
        }
    }
    assert!(semio_os_store_one_item_publication::diagnostics::policy_rejection(MergePolicy::Vigilant, &[]).is_none());
}
