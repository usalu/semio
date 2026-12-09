//! 🧪️ Window ownership for local hover clearing.
use super::{HoverSurface, window_hover_can_clear};

#[test]
fn window_leave_only_clears_the_current_hover_owner() {
    for row in include_str!("🧫️fixtures/hover-window.tsv").lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let [name, channel, owner, requested, window, clear] = columns.as_slice() else {
            panic!("invalid hover owner fixture row {row}");
        };
        let optional = |value: &'static str| (!value.is_empty()).then_some(value);
        let source = |value| optional(value).map(|value| (value != "@panel").then_some(value));
        let owner = source(owner).map(HoverSurface::from_window);
        assert_eq!(
            window_hover_can_clear(optional(channel), owner.as_ref(), requested, source(window)),
            clear.parse::<bool>().unwrap(),
            "{name}",
        );
    }
}

#[test]
fn hover_owner_projection_reads_only_the_current_channel_with_a_live_mark() {
    use semio_plugin_decl_views::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    let state = protocol::InteractionState::default();
    let draft = std::collections::BTreeMap::new();
    let window = |value: &'static str| (value != "@panel").then_some(value);
    for row in include_str!("🧫️fixtures/hover-source-projection.tsv").lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let [name, owner, channel, ids, expected] = columns.as_slice() else {
            panic!("invalid hover projection fixture row {row}");
        };
        let marks = InteractionHoverState::from([("graph".into(), protocol::DomainHover {
            channel: (*channel).into(),
            ids: ids.split(',').filter(|id| !id.is_empty()).map(str::to_owned).collect(),
        })]);
        let owners = (*owner != "-").then(|| ("graph".into(), HoverSurface::from_window(window(owner)))).into_iter().collect();
        let view = InteractionView::new(&state, &marks, &PeerPresenceRoot::EMPTY, &draft).with_hover_owners(&owners);
        assert_eq!(view.hover_source_window("graph", "pointer"), (*expected != "-").then(|| window(expected)), "{name}");
    }
}

/// 🔔️ An interaction verb addressed to a window kind without selection is refused under a code the framework labels in both locales.
#[test]
fn a_selection_verb_addressed_to_a_selectionless_window_is_refused_with_a_localized_notice() {
    use super::INTERACTION_WINDOW_WITHOUT_SELECTION_CODE;
    use semio_ui_locale::{Locale, Terminology};
    let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(INTERACTION_WINDOW_WITHOUT_SELECTION_CODE), "selectAll: window kind preview declares no interaction domain");
    for (locale, expected) in [(Locale::En, "This window has no selection."), (Locale::De, "Dieses Fenster hat keine Auswahl.")] {
        let notice = semio_framework::kernel::fault_notice(&fault, &[], Terminology::Native, locale).expect("the refusal earns a notice");
        assert_eq!((notice.code.as_str(), notice.text.as_str()), (INTERACTION_WINDOW_WITHOUT_SELECTION_CODE, expected));
    }
}

/// 🔔️ An interaction verb naming an undeclared domain, granularity or mode is refused under a code the framework labels in both locales, naming the offending value — never the unlabelled `plugin.internal`.
#[test]
fn an_undeclared_interaction_value_is_refused_with_a_localized_notice_naming_it() {
    use super::{INTERACTION_DOMAIN_UNDECLARED_CODE, INTERACTION_GRANULARITY_UNDECLARED_CODE, INTERACTION_MODE_UNDECLARED_CODE, undeclared_interaction_fault};
    use semio_ui_locale::{Locale, Terminology};
    for (code, param, value, en, de) in [
        (INTERACTION_GRANULARITY_UNDECLARED_CODE, "granularity", "vertex-cloud", "The selection domain does not offer the granularity \"vertex-cloud\".", "Die Auswahldomäne bietet die Granularität \"vertex-cloud\" nicht an."),
        (INTERACTION_MODE_UNDECLARED_CODE, "mode", "lasso", "The selection domain does not offer the selection mode \"lasso\".", "Die Auswahldomäne bietet den Auswahlmodus \"lasso\" nicht an."),
        (INTERACTION_DOMAIN_UNDECLARED_CODE, "domain", "nowhere", "This window does not offer the selection domain \"nowhere\".", "Dieses Fenster bietet die Auswahldomäne \"nowhere\" nicht an."),
    ] {
        let fault = undeclared_interaction_fault(code, "setInteractionGranularity", param, value);
        assert_eq!(fault.code.0, code);
        for (locale, expected) in [(Locale::En, en), (Locale::De, de)] {
            let notice = semio_framework::kernel::fault_notice(&fault, &[], Terminology::Native, locale).unwrap_or_else(|| panic!("{code} earns a notice in {locale:?}"));
            assert_eq!((notice.code.as_str(), notice.text.as_str()), (code, expected));
        }
    }
}
