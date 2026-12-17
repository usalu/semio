#!/usr/bin/env python3
"""🧾 Prepare byte-exact mounted lane extraction from the guarded native fixture."""
from pathlib import Path

ticket = Path(__file__).parent
source = (ticket / "extract-viewer-pair-native-dec12.py").read_text()
old = '''needle = 'assert!(observed&&complete);let replaced=pair(new_render).expect("new pair");'
assert code.count(needle) == 1
code = code.replace(needle, needle + '\\n println!("DRAW_VIEWER_PAIR={}",serde_json::json!({"old":original,"new":replaced}));')'''
new = '''needle = 'let original=pair(old_render).expect("first pair");'
assert code.count(needle) == 1
code = code.replace(needle, needle + \'\\n use semio_plugin::ScenePageSource; let original_raw=with_viewer_lanes(old_render,|a,b,_|(a.lane.page_text(0..a.lane.len()).unwrap().to_string(),b.lane.page_text(0..b.lane.len()).unwrap().to_string())).unwrap();\')
needle = 'assert!(observed&&complete);let replaced=pair(new_render).expect("new pair");'
assert code.count(needle) == 1
code = code.replace(needle, needle + \'\\n let replaced_raw=with_viewer_lanes(new_render,|a,b,_|(a.lane.page_text(0..a.lane.len()).unwrap().to_string(),b.lane.page_text(0..b.lane.len()).unwrap().to_string())).unwrap(); println!("DRAW_VIEWER_PAIR={}",serde_json::json!({"old":[original_raw.0,original_raw.1],"new":[replaced_raw.0,replaced_raw.1]}));\')'''
assert source.count(old) == 1
source = source.replace(old,new).replace("viewer-pair-pixel-test", "viewer-pair-raw-test").replace("viewer-pair-pixels-input.json", "viewer-pair-raw-input.json")
(ticket / "extract-viewer-pair-raw-native-dec12.py").write_text(source)
