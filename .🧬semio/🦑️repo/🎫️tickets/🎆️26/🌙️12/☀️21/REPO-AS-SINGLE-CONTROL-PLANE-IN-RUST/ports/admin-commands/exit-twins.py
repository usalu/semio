"""The TypeScript twins of the admin ports take the outcome table (applied before turn 9: no Rust, no JSON a built crate embeds)."""
import sys

M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
L = M + "📚️library/🏗️build/"
edits = {}

def sub(path, old, new, count=1):
    text = edits.get(path) or open(path).read()
    if text.count(old) != count:
        sys.exit(f"{path}: expected {count} of {old!r}, found {text.count(old)}")
    edits[path] = text.replace(old, new)

host = L + "🏡️resident/⌨️command/🌐️host/🟨️.mjs"
sub(host, 'languages));return 1;}\n   const found=await status()', 'languages));return 3;}\n   const found=await status()')
sub(host, 'fail(say("host-status-timeout",{}));return 1;', 'fail(say("host-status-timeout",{}));return args[0]==="stop"?124:1;')

fleet = L + "🚢️fleet-status/⌨️command/🟦️.ts"
sub(fleet, 'if(rest.length!==1||rest[0]!=="apply")throw Error(both("error.hostnameSyntax"));', 'if(rest.length!==1||rest[0]!=="apply"){(ports.refuse??console.error)(both("error.hostnameSyntax"));return 2;}')
sub(fleet, 'return {text:"",exitCode:2};}throw error;', 'return {text:"",exitCode:4};}throw error;')

topology = M + "🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts"
sub(topology, "  await applyFleetHostnameV1({root:workspace,language,", "  let outcome;\n  try{outcome=await applyFleetHostnameV1({root:workspace,language,")
sub(topology, "...context.platform===undefined?{}:{platform:context.platform as NodeJS.Platform}});\n  return {text:lines.join(\"\\n\"),exitCode:0};",
    "...context.platform===undefined?{}:{platform:context.platform as NodeJS.Platform}});}\n  catch(error){const path=join(workspace,\".cache\",\"f\",\"machine.json\");if(!(error instanceof Error)||error.message!==fleetAddressTextV1(language,\"hostname.missing\",{path}))throw error;return {text:error.message,exitCode:69};}\n  return {text:lines.join(\"\\n\"),exitCode:outcome===\"declined\"?130:outcome===\"unsupported\"?69:0};")
sub(topology, 'import {applyFleetHostnameV1} from "../🧭️addresses/🟦️.ts";', 'import {applyFleetHostnameV1,fleetAddressTextV1} from "../🧭️addresses/🟦️.ts";')

tests = L + "🚢️fleet-status/🧪️tests/🟦️.ts"
sub(tests, "expect(declined.code).toBe(0);", "expect(declined.code).toBe(130);")
sub(tests, "expect(noTerminal).toBe(2);", "expect(noTerminal).toBe(4);")
sub(tests, 'await expect(drive(["hostname","apply","--yes"],"y")).rejects.toThrow();\n  await expect(drive(["hostname"],"y")).rejects.toThrow("repo fleet hostname apply");',
    'expect((await drive(["hostname","apply","--yes"],"y")).code).toBe(2);\n  expect((await drive(["hostname"],"y")).code).toBe(2);')

schema = L + "🚢️fleet-status/🕸️mesh/🧬️schema/🔣️.json"
sub(schema, '"usage": 2,\n     "cancelled": 130,', '"usage": 2,\n     "refused": 3,\n     "unavailable": 69,\n     "cancelled": 130,')
mesh = L + "🚢️fleet-status/🕸️mesh/⌨️command/🟦️.ts"
sub(mesh, "if(refusal!==undefined){refuse(say(refusal.key,refusal.values));return policy.exit.usage;}}", 'if(refusal!==undefined){refuse(say(refusal.key,refusal.values));return refusal.values?.reason==="verb-refused"?policy.exit.refused:policy.exit.usage;}}')
sub(mesh, "script:installed.script}));return policy.exit.usage;}", "script:installed.script}));return policy.exit.unavailable;}")
sub(mesh, '   if(outcome.error!==undefined){refuse(say("refuse.spawn",{script:installed.script,error:outcome.error}));return policy.exit.usage;}', '   if(outcome.error!==undefined){refuse(say("refuse.spawn",{script:installed.script,error:outcome.error}));return policy.exit.unavailable;}')

for path, text in edits.items():
    open(path, "w").write(text)
    print(path)
