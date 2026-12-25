#!/usr/bin/env python3
"""🧭️ Gateway only: history-edit and tool-run verbs preview as view-session verbs, and capabilities_search names framework actions
for a plugin owner: python3 apply.py (safe to run twice; --list prints the touched files)."""
import os, shutil, sys

os.chdir('/Users/ueli/Documents/semio')
COPY = sys.argv[sys.argv.index('--root') + 1] + '/' if '--root' in sys.argv else '.cache/native-mcp/src/'

NEW = ['🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🧪️tests/🧫️fixtures/session-verbs.json', '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🧫️fixtures/framework-actions.json']
EDITS = [
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs', '                },\n                AppCommand::PureCommand { capability_id, input, view_state } => {', '                },\n                AppCommand::PureCommand { capability_id, .. } if runs_only_in_view_session(&capability_id) => view_session_preview(),\n                AppCommand::PureCommand { capability_id, input, view_state } => {'),
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs', '\n/// 🎞️ The preview of such a verb: no operation, marked to run in the view session.', '\n/// 🕰️ The framework\'s stateful session verbs (history editing, tool runs): the guest drives them on its command lane only and\n/// has no transaction preview for them, so their preview is the view session\'s and `action_invoke` runs them there.\n#[cfg(not(target_arch = "wasm32"))]\npub fn runs_only_in_view_session(capability_id: &str) -> bool {\n    capability_id.strip_prefix("framework.").is_some_and(|verb| verb.starts_with("historyEdit") || verb.starts_with("toolRun"))\n}\n\n#[cfg(all(test, not(target_arch = "wasm32")))]\nmod session_verb_tests {\n    #[test]\n    fn the_stateful_session_verbs_are_the_ones_the_shared_cases_name() {\n        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/session-verbs.json")).expect("corpus");\n        for (expected, key) in [(true, "session"), (false, "other")] {\n            for id in cases[key].as_array().expect(key) {\n                assert_eq!(super::runs_only_in_view_session(id.as_str().expect("id")), expected, "{id}");\n            }\n        }\n    }\n}\n\n/// 🎞️ The preview of such a verb: no operation, marked to run in the view session.'),
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️discovery-tools/🦀️.rs', '    let search_hits: Vec<SearchHit> = hits.iter().skip(window.offset).take(window.size).filter_map(|hit| catalog.get(&hit.capability_id).map(|capability| to_schema_search_hit(capability, hit.score))).collect();\n    let structured = serde_json::json!({ "results": search_hits, "total": total, "nextCursor": window.next_cursor(total) });\n    CallToolResult::ok(vec![ContentBlock::Text { text: format!("{} of {total} result(s) for {query:?}", search_hits.len()) }], Some(structured))', '    let search_hits: Vec<SearchHit> = hits.iter().skip(window.offset).take(window.size).filter_map(|hit| catalog.get(&hit.capability_id).map(|capability| to_schema_search_hit(capability, hit.score))).collect();\n    let mut structured = serde_json::json!({ "results": search_hits, "total": total, "nextCursor": window.next_cursor(total) });\n    if let Some(actions) = framework_actions_of(catalog, &query, &filters) {\n        structured["frameworkActions"] = serde_json::json!(actions);\n    }\n    CallToolResult::ok(vec![ContentBlock::Text { text: format!("{} of {total} result(s) for {query:?}", search_hits.len()) }], Some(structured))'),
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️discovery-tools/🦀️.rs', '\npub fn capabilities_search_handler(catalog: &Catalog, arguments: serde_json::Value) -> CallToolResult {', '\n/// 🧰️ A search narrowed to one plugin hides what the framework adds to that plugin\'s editors (undo, clipboard, selection,\n/// history editing, tool runs), which an agent filtering by owner would never learn of: the framework actions matching the\n/// same query and filters, named beside the plugin\'s own. `None` when `owner` names no plugin.\nfn framework_actions_of(catalog: &Catalog, query: &str, filters: &SearchFilters) -> Option<Vec<String>> {\n    let owner = filters.owner.as_deref()?;\n    let plugin = catalog.entries.iter().any(|capability| matches!(&capability.owner, CapabilityOwner::Plugin { plugin_id, .. } if plugin_id == owner));\n    plugin.then(|| {\n        let filters = SearchFilters { owner: Some("framework".to_string()), artifact_kind: None, ..filters.clone() };\n        search(catalog, query, &filters).into_iter().take(SEARCH_PAGE_MAX).map(|hit| hit.capability_id).collect()\n    })\n}\n\npub fn capabilities_search_handler(catalog: &Catalog, arguments: serde_json::Value) -> CallToolResult {'),
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️discovery-tools/🦀️.rs', '\nuse semio_os_mcp_catalog::catalog::{CapabilityKind, Catalog};\nuse semio_os_mcp_catalog::search::{SearchFilters, search};', '\nuse semio_os_mcp_catalog::catalog::{CapabilityKind, CapabilityOwner, Catalog};\nuse semio_os_mcp_catalog::search::{SearchFilters, search};'),
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧬️schema/🧭️core-and-mutation-tool-schemas/🦀️.rs', 'pub fn capabilities_search_output_shape() -> serde_json::Value {\n    serde_json::json!({ "type": "object", "properties": { "results": { "type": "array" }, "total": { "type": "integer" }, "nextCursor": { "type": ["string", "null"] } } })\n}', 'pub fn capabilities_search_output_shape() -> serde_json::Value {\n    serde_json::json!({ "type": "object", "properties": { "results": { "type": "array" }, "total": { "type": "integer" }, "nextCursor": { "type": ["string", "null"] }, "frameworkActions": { "type": "array", "items": { "type": "string" }, "description": "With `owner` naming a plugin: the framework actions matching the same query, which run on that plugin\'s artifacts too (pass `target.artifactRef`). — Nennt `owner` ein Plugin: die zur selben Suche passenden Framework-Aktionen, die auch auf dessen Artefakten laufen (`target.artifactRef` angeben)." } } })\n}'),
    ('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🦀️.rs', '    assert_eq!(structured["results"][0]["capabilityId"], "cad.editor.cmd.translateSelection");\n}', '    assert_eq!(structured["results"][0]["capabilityId"], "cad.editor.cmd.translateSelection");\n}\n\n#[test]\nfn a_search_narrowed_to_a_plugin_names_the_framework_actions_beside_it() {\n    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/framework-actions.json")).expect("cases");\n    let server = fixture_server();\n    for case in cases.as_array().expect("cases") {\n        let structured = server.tools.call("capabilities_search", case["arguments"].clone()).expect("known tool").structured_content.expect("structured content");\n        match case["names"].as_str() {\n            Some(id) => assert!(structured["frameworkActions"].as_array().is_some_and(|ids| ids.iter().any(|named| named == id)), "{}: {structured}", case["id"]),\n            None => assert!(structured.get("frameworkActions").is_none(), "{}: {structured}", case["id"]),\n        }\n    }\n}'),
]

if sys.argv[1:] == ['--list']:
    print('\n'.join(dict.fromkeys([path for path, _, _ in EDITS] + NEW)))
    sys.exit()
writes, problems = {}, []
for path, old, new in EDITS:
    text = writes[path] if path in writes else open(COPY + path, encoding='utf-8').read()
    if new in text:
        continue
    if text.count(old) != 1:
        problems.append(f'{path}: {text.count(old)} matches of {old[:100]!r}')
        continue
    writes[path] = text.replace(old, new)
for path in NEW:
    if not os.path.exists(path):
        problems.append(f'{path}: missing in the live tree')
if problems:
    sys.exit('\n'.join(problems))
for path, text in writes.items():
    open(COPY + path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
for path in NEW:
    os.makedirs(os.path.dirname(COPY + path), exist_ok=True)
    shutil.copyfile(path, COPY + path)
    print('copied', path)
