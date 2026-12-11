import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {socketFrames} from "./signed-hub-socket.mjs";
const cases=JSON.parse(readFileSync(new URL("./signed-hub-socket-cases.json",import.meta.url),"utf8"));
for(const c of cases){const sockets=new Map([['a',{}],['b',{}]]),log=c.events.map(e=>({socket:sockets.get(e.socket),frame:{OriginalPage:{request_id:e.id}}}));assert.deepEqual(socketFrames(log,sockets.get(c.socket),'OriginalPage').map(x=>x.request_id),c.ids)}
console.log('socket correlation: '+cases.length+' cases passed');
