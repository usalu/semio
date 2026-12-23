#!/usr/bin/env python3
"""🧭️ Brings the one action-address rule of the live tree into the build copy by its anchors: python3 apply.py. Every file is
checked first; nothing is written unless all anchors fit. Re-running is a no-op."""
import os, shutil, sys

os.chdir('/Users/ueli/Documents/semio')
COPY = '.cache/native-mcp/src/'
M = '🧰️framework/🛍️products/💻️os/🔨️modules/'
R = '🔌️plugin/🪟️window-kits/🦀️.rs'
D = '🔌️plugin/🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs'
A = '🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs'
P = '🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs'
NEW = ['🔌️plugin/🪟️window-kits/🧪️tests/🧭️action-address/🦀️.rs', '🔌️plugin/🪟️window-kits/🧪️tests/🧭️action-address/🧫️fixtures/action-address.json']
writes, problems = {}, []


def edit(path, old, new):
    text = writes.get(path) or open(COPY + M + path, encoding='utf-8').read()
    if new in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path}: {text.count(old)} matches of {old[:90]!r}')
        return
    writes[path] = text.replace(old, new)


def live(path, start, end):
    text = open(M + path, encoding='utf-8').read()
    at = text.index(start)
    return text[at:text.index(end, at)]


methods = live(R, '    /// 🧭️ The one rule of an action address', '    #[doc(hidden)]\n    pub async fn has_mode(')
edit(R, '    #[doc(hidden)]\n    pub async fn has_mode(', methods + '    #[doc(hidden)]\n    pub async fn has_mode(')
law = live(R, '/// 🚫️ The fault code of an action address', '#[cfg(test)]\n#[path = "🧪️tests/📤️json-bridge/🦀️.rs"]')
edit(R, '#[cfg(test)]\n#[path = "🧪️tests/📤️json-bridge/🦀️.rs"]', law + '#[cfg(test)]\n#[path = "🧪️tests/📤️json-bridge/🦀️.rs"]')
edit(D, 'match self.tools.registry.window_action(&address.window_kind_id, &address.action_id).await {', 'match self.tools.registry.addressed_action(&address.window_kind_id, &address.action_id).await {')
edit(D, 'None => example_command_kind.or(reserved_kind).ok_or_else(|| plugin_sdk_fault(format!("window kind {} does not own action {}", address.window_kind_id, address.action_id)))?,', 'None => example_command_kind.or(reserved_kind).ok_or_else(|| self.tools.registry.address_fault(&address.window_kind_id, &address.action_id))?,')
edit(A, '        if address.window_kind_id != "*" && reserved_kind.is_none() && self.tools.registry.window_action(&address.window_kind_id, &address.action_id).await.is_none() {\n            return Err((plugin_sdk_fault(format!("window kind {} does not own action {}", address.window_kind_id, address.action_id))).into());\n        }', '        if reserved_kind.is_none() && !matches!(address.action_id.as_str(), "copy" | "cut" | "paste") && self.tools.registry.addressed_action(&address.window_kind_id, &address.action_id).await.is_none() {\n            return Err(self.tools.registry.address_fault(&address.window_kind_id, &address.action_id).into());\n        }')
edit(A, '        let declared = match address.window_kind_id.as_str() {\n            "*" => self.tools.registry.get(&address.action_id).map(|action| action.args.clone()),\n            kind => self.tools.registry.window_action(kind, &address.action_id).await.map(|action| action.args.clone()),\n        }\n        .unwrap_or_default();', '        let declared = self.tools.registry.addressed_action(&address.window_kind_id, &address.action_id).await.map(|action| action.args.clone()).unwrap_or_default();')
edit(P, '        "capability-denied" => GatewayError::new(GatewayErrorCode::PermissionDenied, fault.message.clone()),', '        "capability-denied" => GatewayError::new(GatewayErrorCode::PermissionDenied, fault.message.clone()),\n        "action.address-unknown" => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),')

if problems:
    sys.exit('\n'.join(problems))
for path, text in writes.items():
    open(COPY + M + path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
for path in NEW:
    os.makedirs(os.path.dirname(COPY + M + path), exist_ok=True)
    shutil.copyfile(M + path, COPY + M + path)
    print('copied', path)
