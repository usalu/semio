#!/usr/bin/env python3
"""📶 Generate the Process dev folder-watch reconnect browser case."""
from pathlib import Path
import runpy

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
m["S"].clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
m["load_empty"]("R0")
m["step"]("R1 folder watch opens on the dev stream channel", """
const mux=await import(window.__reconnectFixture.moduleUrl);
const offset=window.__reconnectSockets.length;
const url=(location.protocol==='https:'?'wss:':'ws:')+'//'+location.host+'/semio-stream-mux';
const channel=new mux.StreamMuxChannelV1(mux.webSocketStreamMuxTransportV1(url));
const modes=[], ends=[];
const subscription=channel.open("backbone.folder",window.__reconnectFixture.folderUri,{opened:mode=>modes.push(mode),end:(reason,detail)=>ends.push([reason,detail])});
window.__reconnect={channel,subscription,modes,ends,offset};
await h.until(()=>modes.includes('fresh')&&channel.census().open,60000,'fresh folder watch');
const state=await window.__m.snap();
h.ok(state.n===0&&Number.isFinite(state.vol)&&Math.abs(state.vol-1)<0.001,'initial document '+h.json(state));
window.__reconnect.before=state;window.__reconnect.links=channel.census().links;
return h.json({modes,links:window.__reconnect.links,state});
""", timeoutMs=90000)
m["step"]("R2 close active stream socket", """
const socket=window.__reconnectSockets[window.__reconnect.offset];
h.ok(socket&&socket.readyState===WebSocket.OPEN,'probe stream socket is not open');
socket.close(1000,'test reconnect');
return 'closed';
""", settleMs=500)
m["step"]("R3 folder watch resumes and document stays available", """
const r=window.__reconnect;
await h.until(()=>r.modes.includes('resumed')&&r.channel.census().open&&r.channel.census().links>window.__reconnect.links,90000,'resumed watch on new link');
h.ok(!r.ends.length,'watch ended '+h.json(r.ends));
const state=await window.__m.snap();
h.ok(state.n===r.before.n&&Number.isFinite(state.vol)&&Math.abs(state.vol-r.before.vol)<1e-6,'document changed '+h.json(state));
return h.json({modes:r.modes,census:r.channel.census(),state});
""", timeoutMs=120000)
m["apply"]("R4", "Generic Saw", "Cut", "cut")
m["step"]("R5 close the probe subscription", "window.__reconnect.subscription.close();return 'closed'")
m["save"]("process-actions-reconnect.json")
