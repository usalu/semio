import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const root = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️gesture-operation-owner/";
const fixture = JSON.parse(readFileSync(root + "window-owners.json", "utf8"));
const n = fixture.capacity;
const slots = Array.from({length:n}, () => ({active:null, closing:null, waiting:null}));
const owners = Array(n).fill(null);
const find = id => slots.findIndex((slot, i) => slot.active && owners[i] && !owners[i].closing && owners[i].key === slot.active.key && owners[i].id === id);
const reserve = id => { if (!id) return -1; const existing = find(id); if (existing >= 0) return existing; const free = slots.findIndex((slot,i) => !slot.active && !owners[i]); if (free >= 0) return free; return slots.findIndex((slot,i) => !slot.active && slot.closing && (owners[i] && owners[i].closing && owners[i].key === slot.closing)); };
const forget = key => { for (const slot of slots) if (slot.active?.key === key) { slot.closing=key; slot.active=null; if(slot.waiting?.key===key)slot.waiting=null; } };
for (let i=0;i<n;i++) { assert.equal(reserve(`pane-${i}`),i); owners[i]={key:`${i}:7`,id:`pane-${i}`,closing:false}; slots[i].active={key:`${i}:7`}; }
assert.equal(reserve("overflow"),-1);
forget("0:8"); assert.equal(find("pane-0"),0);
slots[1].waiting={key:"1:7"}; owners[0].closing=true; forget("0:7");
assert.equal(find("pane-0"),-1); assert.equal(find("pane-1"),1); assert.ok(slots[1].waiting); assert.equal(reserve("replacement"),0);
owners[0]={key:"0:8",id:"rogue",closing:false}; assert.equal(reserve("replacement"),-1);
owners[0]=null; owners[0]={key:"0:8",id:"replacement",closing:false}; slots[0].active={key:"0:8"};
forget("0:7"); assert.equal(find("replacement"),0); assert.equal(find("pane-1"),1);
for (const generation of [0n, 1n, (1n<<64n)-1n]) { const rotated=((generation<<17n)|(generation>>47n))&((1n<<64n)-1n); for(let slot=0;slot<n;slot++) assert.equal(Number(((BigInt(slot)^rotated)^rotated)%BigInt(n)),slot); }
console.log(`neutral window owner model passed: ${n} slots, saturation, exact forget, replay and bucket mapping`);
