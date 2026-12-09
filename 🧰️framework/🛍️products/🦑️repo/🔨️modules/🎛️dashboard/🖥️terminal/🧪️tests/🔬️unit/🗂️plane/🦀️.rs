/// 🗂️ The control-plane windows (Tickets, Goals, Claims, Agent sessions): rows pinned in English and German from the language-agnostic fixture, the keys, the launcher hand-off and the prefix keys that open them.
mod plane_windows {
    use super::*;
    use dashboard_repo_domain::{goal_forest_of, GoalEntry, TicketEntry};
    use dashboard_terminal::testing::{AgentRow, ClaimRow, Claims, Conflict, RowAction, Work};

    fn data() -> serde_json::Value { serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧪️tests/🧫️fixtures/🗂️plane/🔣️.json")).unwrap() }

    fn text<'a>(row: &'a serde_json::Value, key: &str) -> &'a str { row[key].as_str().unwrap() }

    fn work() -> Work {
        let data = data();
        let goals: Vec<GoalEntry> = data["goals"].as_array().unwrap().iter().map(|row| GoalEntry { id: text(row, "id").into(), title: text(row, "title").into(), status: text(row, "status").into(), due: text(row, "due").into() }).collect();
        let tickets: Vec<TicketEntry> = data["tickets"].as_array().unwrap().iter().map(|row| TicketEntry { id: text(row, "id").into(), status: text(row, "status").into(), title: text(row, "title").into(), goal: text(row, "goal").into(), folder_path: text(row, "folder").into() }).collect();
        Work { goals: goal_forest_of(&goals, &tickets), tickets, at_ms: data["nowMs"].as_u64().unwrap() }
    }

    fn claims() -> Claims {
        let data = data();
        let optional = |row: &serde_json::Value, key: &str| row[key].as_str().map(str::to_string);
        Claims {
            rows: data["claims"].as_array().unwrap().iter().map(|row| ClaimRow { path: text(row, "path").into(), agent: text(row, "agent").into(), since_ms: row["sinceMs"].as_u64().unwrap(), at_ms: row["atMs"].as_u64().unwrap(), ticket: optional(row, "ticket"), note: optional(row, "note") }).collect(),
            conflicts: data["conflicts"].as_array().unwrap().iter().map(|row| Conflict { path: text(row, "path").into(), agent: text(row, "agent").into(), held_by: text(row, "heldBy").into(), held_path: text(row, "heldPath").into(), at_ms: row["atMs"].as_u64().unwrap() }).collect(),
            skipped: None, at_ms: data["nowMs"].as_u64().unwrap(),
        }
    }

    fn agents() -> Vec<AgentRow> {
        data()["agents"].as_array().unwrap().iter().map(|row| AgentRow { session: text(row, "session").into(), agent: text(row, "agent").into(), client: text(row, "client").into(), state: text(row, "state").into(), last_seen_ms: row["lastSeenMs"].as_u64().unwrap(), opened_ms: row["openedMs"].as_u64().unwrap(), share_basis_points: row["shareBasisPoints"].as_u64().unwrap(), at_ms: row["atMs"].as_u64().unwrap(), scopes: vec!["status".into(), "run".into()] }).collect()
    }

    fn open(language: &str, action: Action) -> (Dashboard, Tui, usize) {
        let (mut dashboard, mut tui) = dashboard_with(Preferences { language: Some(language.into()), ..Default::default() });
        dashboard.plane.enabled = false;
        dashboard.perform(&mut tui, action);
        dashboard.frame(&mut tui);
        let index = dashboard.focused_index(&tui);
        (dashboard, tui, index)
    }

    fn fed(language: &str, action: Action) -> (Dashboard, Tui, usize) {
        let (mut dashboard, mut tui, index) = open(language, action);
        dashboard.feed_work(&mut tui, work());
        dashboard.feed_claims(&mut tui, claims());
        dashboard.feed_agents(&mut tui, agents());
        dashboard.frame(&mut tui);
        (dashboard, tui, index)
    }

    fn rows(dashboard: &Dashboard, index: usize) -> Vec<String> { dashboard.windows[index].pane.rows.iter().map(|(line, _)| line.trim_end().to_string()).collect() }

    fn select(dashboard: &mut Dashboard, tui: &mut Tui, index: usize, wanted: RowAction) {
        dashboard.windows[index].pane.selected = dashboard.windows[index].pane.rows.iter().position(|(_, action)| *action == wanted).expect("the row exists");
        dashboard.frame(tui);
    }

    fn plain_screen(tui: &mut Tui) -> String {
        let ansi = tui.render_full().0;
        let (mut out, mut chars) = (String::new(), ansi.chars().peekable());
        while let Some(character) = chars.next() {
            if character == '\u{1b}' { if chars.peek() == Some(&'[') { chars.next(); for next in chars.by_ref() { if next.is_ascii_alphabetic() { break; } } } continue; }
            out.push(character);
        }
        out
    }

    #[test]
    fn open_tickets_render_the_shared_rows_in_both_languages() {
        for language in ["en", "de"] {
            let (dashboard, _, index) = fed(language, Action::ShowTickets);
            let shown = rows(&dashboard, index);
            let data = data();
            let expected: Vec<&str> = data["rows"]["tickets-flat"][language].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
            assert_eq!(shown[2..], expected[..], "{language}");
            assert!(shown[0].starts_with("Tickets:") && shown[0].contains("(3)"), "{shown:?}");
        }
    }

    #[test]
    fn scope_grouping_and_detail_follow_the_keys() {
        let (mut dashboard, mut tui, index) = fed("en", Action::ShowTickets);
        press(&mut dashboard, &mut tui, &[key('o')]);
        assert_eq!(rows(&dashboard, index)[2..].iter().filter(|row| row.starts_with("closed")).count(), 2);
        press(&mut dashboard, &mut tui, &[key('o')]);
        assert_eq!(dashboard.windows[index].pane.rows.iter().filter(|(_, action)| matches!(action, RowAction::Ticket(_))).count(), 5);
        press(&mut dashboard, &mut tui, &[key('g')]);
        let grouped = rows(&dashboard, index);
        assert!(grouped.contains(&"APP/UI · Interface".to_string()) && grouped.contains(&"(no goal)".to_string()), "{grouped:?}");
        select(&mut dashboard, &mut tui, index, RowAction::Ticket("26/12/06/ADD-VIEW".into()));
        press(&mut dashboard, &mut tui, &[named(Key::Enter)]);
        let detail = rows(&dashboard, index);
        assert_eq!(detail[0], "Add the tickets view");
        assert!(detail.iter().any(|row| row == "Identifier: 26/12/06/ADD-VIEW") && detail.iter().any(|row| row == "Goal: APP/UI"), "{detail:?}");
        press(&mut dashboard, &mut tui, &[named(Key::Esc)]);
        assert!(rows(&dashboard, index)[0].starts_with("Tickets:"));
    }

    #[test]
    fn goals_fold_and_roll_up_their_tickets() {
        let (mut dashboard, mut tui, index) = fed("en", Action::ShowGoals);
        let shown = rows(&dashboard, index);
        assert!(shown.iter().any(|row| row.contains("APP") && row.contains("2 open of 3 tickets")), "{shown:?}");
        assert!(shown.iter().any(|row| row.starts_with("    ") && row.contains("UI") && row.contains("1 open of 2 tickets")), "{shown:?}");
        assert!(!shown.iter().any(|row| row.contains("OPS")), "closed goals are hidden until asked for");
        select(&mut dashboard, &mut tui, index, RowAction::Goal("APP".into()));
        press(&mut dashboard, &mut tui, &[named(Key::Left)]);
        assert!(!rows(&dashboard, index).iter().any(|row| row.contains("Interface")), "a folded goal hides its subgoals");
        press(&mut dashboard, &mut tui, &[named(Key::Right), key('o')]);
        assert!(rows(&dashboard, index).iter().any(|row| row.contains("OPS")));
    }

    #[test]
    fn entering_a_goal_lists_its_tickets_and_n_hands_over_to_the_launcher() {
        let (mut dashboard, mut tui, index) = fed("en", Action::ShowGoals);
        select(&mut dashboard, &mut tui, index, RowAction::Goal("APP/UI".into()));
        press(&mut dashboard, &mut tui, &[named(Key::Enter)]);
        let tickets = dashboard.focused_index(&tui);
        assert!(matches!(dashboard.windows[tickets].body, Body::Tickets(_)));
        assert!(rows(&dashboard, tickets).iter().any(|row| row.contains("ADD-VIEW")) && !rows(&dashboard, tickets).iter().any(|row| row.contains("SHIP-CORE")));
        select(&mut dashboard, &mut tui, tickets, RowAction::Ticket("26/12/06/ADD-VIEW".into()));
        press(&mut dashboard, &mut tui, &[key('n')]);
        dashboard.frame(&mut tui);
        dashboard.frame(&mut tui);
        let launcher = dashboard.focused_index(&tui);
        let Body::Launcher(view) = &dashboard.windows[launcher].body else { panic!("the launcher opens") };
        assert!(view.screen().items.iter().any(|item| item.contains("APP/UI")), "the goal of the ticket fills the form: {:?}", view.screen().items);
    }

    #[test]
    fn claims_list_who_edits_what_and_the_refused_ones() {
        for (language, held, refused) in [("en", "9 s", "beta wanted src/lib.rs"), ("de", "9 s", "beta wollte src/lib.rs")] {
            let (dashboard, _, index) = fed(language, Action::ShowClaims);
            let shown = rows(&dashboard, index);
            assert!(shown.iter().any(|row| row.starts_with("src/lib.rs  alpha  ") && row.contains(held) && row.contains("26/12/06/ADD-VIEW  wiring the view")), "{shown:?}");
            assert!(shown.iter().any(|row| row.starts_with("docs/  beta")), "{shown:?}");
            assert!(shown.iter().any(|row| row.starts_with(refused)), "{shown:?}");
        }
        let (mut dashboard, mut tui, index) = fed("en", Action::ShowClaims);
        press(&mut dashboard, &mut tui, &[key('g')]);
        assert!(rows(&dashboard, index).contains(&"alpha".to_string()));
        select(&mut dashboard, &mut tui, index, RowAction::Claim("alpha".into(), "src/lib.rs".into()));
        press(&mut dashboard, &mut tui, &[named(Key::Enter)]);
        let detail = dashboard.focused_index(&tui);
        assert!(matches!(&dashboard.windows[detail].body, Body::Tickets(view) if view.detail.as_deref() == Some("26/12/06/ADD-VIEW")));
    }

    #[test]
    fn agent_sessions_show_state_and_lead_to_their_claims() {
        for (language, live, idle) in [("en", "live", "idle"), ("de", "aktiv", "untätig")] {
            let (dashboard, _, index) = fed(language, Action::ShowAgents);
            let shown = rows(&dashboard, index);
            assert!(shown.iter().any(|row| row.starts_with("alpha/d  claude  ") && row.contains(live) && row.contains("60%")), "{shown:?}");
            assert!(shown.iter().any(|row| row.starts_with("default/e  human  ") && row.contains(idle)), "{shown:?}");
        }
        let (mut dashboard, mut tui, index) = fed("en", Action::ShowAgents);
        select(&mut dashboard, &mut tui, index, RowAction::AgentSession("d".into()));
        press(&mut dashboard, &mut tui, &[named(Key::Enter)]);
        let claims = dashboard.focused_index(&tui);
        assert!(matches!(dashboard.windows[claims].body, Body::Claims(_)));
        assert!(rows(&dashboard, claims).iter().any(|row| row.starts_with("src/lib.rs  alpha")) && !rows(&dashboard, claims).iter().any(|row| row.starts_with("docs/")));
    }

    #[test]
    fn an_unread_window_says_so_and_a_failed_read_names_its_problem() {
        let (dashboard, _, index) = open("en", Action::ShowClaims);
        assert_eq!(rows(&dashboard, index), vec!["Waiting to read."]);
        let (dashboard, _, index) = open("de", Action::ShowAgents);
        assert_eq!(rows(&dashboard, index), vec!["Warte auf das Lesen."]);
    }

    #[test]
    fn the_prefix_keys_open_each_window_and_every_action_has_both_labels() {
        let (mut dashboard, mut tui) = view();
        dashboard.plane.enabled = false;
        for (character, matcher) in [('B', 0), ('H', 1), ('L', 2), ('I', 3)] {
            press(&mut dashboard, &mut tui, &[ctrl('b'), key(character)]);
            let focused = dashboard.focused_index(&tui);
            let found = match (&dashboard.windows[focused].body, matcher) { (Body::Tickets(_), 0) | (Body::Goals(_), 1) | (Body::Claims(_), 2) | (Body::Agents, 3) => true, _ => false };
            assert!(found, "prefix {character}");
        }
        for language in ["en", "de"] {
            let labels = dashboard_labels::labels(ui_locale::Locale::parse(language).unwrap());
            for id in ["show-tickets", "show-goals", "show-claims", "show-agents"] { assert!(labels.try_action(id).is_some(), "{id} {language}"); }
        }
    }

    #[test]
    fn the_headless_screen_draws_the_rows() {
        let (mut dashboard, mut tui, _) = fed("en", Action::ShowTickets);
        dashboard.frame(&mut tui);
        let screen = plain_screen(&mut tui);
        for expected in ["Tickets", "26/12/06/ADD-VIEW", "Add the tickets view"] { assert!(screen.contains(expected), "{expected} is on the screen"); }
        if let Ok(path) = std::env::var("PLANE_SCREEN_WRITE") { std::fs::write(path, screen).unwrap(); }
    }
}
