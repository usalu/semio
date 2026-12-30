// 🔢️ Stages audited current v27 authorities only. Apply atomically with the complete wire and regenerated packages.
import {readFile,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
const changes=[
  {
    "f": "🧰️framework/🔨️modules/📇️directory/🧬️schema/📂️document-open/🟦️.ts",
    "from": "DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1 = 26;",
    "to": "DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1 = 27;",
    "count": 1
  },
  {
    "f": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧬️schema/🔣️.json",
    "from": "\"appChannelVersion\": {\n          \"const\": 26\n        }",
    "to": "\"appChannelVersion\": {\n          \"const\": 27\n        }",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧬️schema/🔣️.json",
    "from": "\"appChannelVersion\": {\n              \"const\": 26\n            }",
    "to": "\"appChannelVersion\": {\n              \"const\": 27\n            }",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔣️.json",
    "from": "\"appChannelVersion\": {\n                  \"const\": 26\n                }",
    "to": "\"appChannelVersion\": {\n                  \"const\": 27\n                }",
    "count": 3
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🧬️schema/🔣️.json",
    "from": "\"channelVersion\": { \"const\": 26 }",
    "to": "\"channelVersion\": { \"const\": 27 }",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "from": "\"appChannelVersion\": {\n          \"const\": 26\n        }",
    "to": "\"appChannelVersion\": {\n          \"const\": 27\n        }",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "from": "\"appChannelVersion\": {\n              \"const\": 26\n            }",
    "to": "\"appChannelVersion\": {\n              \"const\": 27\n            }",
    "count": 3
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json",
    "from": "\"appChannelVersion\": {\n              \"const\": 26\n            }",
    "to": "\"appChannelVersion\": {\n              \"const\": 27\n            }",
    "count": 1
  },
  {
    "f": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "from": "BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION = 26;",
    "to": "BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION = 27;",
    "count": 1
  },
  {
    "f": "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts",
    "from": "APP_CHANNEL_VERSION = 26;",
    "to": "APP_CHANNEL_VERSION = 27;",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs",
    "from": "pub const CHANNEL_VERSION: u32 = 26;",
    "to": "pub const CHANNEL_VERSION: u32 = 27;",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🧪️testing/⚖️scale/🦀️.rs",
    "from": "const CHANNEL_VERSION: u32 = 26;",
    "to": "const CHANNEL_VERSION: u32 = 27;",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json",
    "from": "\"channelVersion\": 26",
    "to": "\"channelVersion\": 27",
    "count": 1
  },
  {
    "f": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧪️tests/🔣️.json",
    "from": "\"appChannelVersion\": 26",
    "to": "\"appChannelVersion\": 27",
    "count": 3
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🔣️.json",
    "from": "\"channelVersion\": 26",
    "to": "\"channelVersion\": 27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🪪️document-identity-wire/🔣️.json",
    "from": "\"channelVersion\": 26",
    "to": "\"channelVersion\": 27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json",
    "from": "\"appChannelVersion\": 26",
    "to": "\"appChannelVersion\": 27",
    "count": 8
  },
  {
    "f": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🧪️tests/demand.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🧪️tests/receiver.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/operation-completion.test.ts",
    "from": "appChannelVersion: 26",
    "to": "appChannelVersion: 27",
    "count": 2
  },
  {
    "f": "🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion: 26",
    "to": "appChannelVersion: 27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/✅️ack-control/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️control/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️scheduler/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️transport/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🧺️escrow/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🧪️tests/custody.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️window-selection/🧪️tests/🟦️.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 2
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/claimed-retirement.test.ts",
    "from": "appChannelVersion:26",
    "to": "appChannelVersion:27",
    "count": 2
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🪟️browser-actor-messages/🧾️witness/🟦️.test.ts",
    "from": "appChannelVersion: 26",
    "to": "appChannelVersion: 27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🧪️tests/🔣️secondary.json",
    "from": "\"appChannelVersion\":26",
    "to": "\"appChannelVersion\":27",
    "count": 1
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🔣️.json",
    "from": "\"appChannelVersion\": 26",
    "to": "\"appChannelVersion\": 27",
    "count": 1
  }
];
const updates=new Map();
for(const {f,from,to,count} of changes){const p=join(process.cwd(),f),s=updates.has(p)?updates.get(p):await readFile(p,'utf8');const observed=s.split(from).length-1;if(observed!==count)throw Error('version anchor mismatch '+f+': '+observed+' vs '+count);updates.set(p,s.split(from).join(to))}
if(process.argv.includes('--apply'))for(const [p,s] of updates)await writeFile(p,s);else console.log('validated '+changes.length+' anchors in '+updates.size+' files; nothing mounted');
