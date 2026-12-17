const {plannedEdits}=await import("./compose-tenoner-dowel-replay-owner.mjs");
const [p,,value]=plannedEdits.find(([p])=>p.endsWith("🌳tree/📍️placement/🦀️.rs"));
const hits=[...new Set([...value.matchAll(/\b\w+\.(material|bore|member_id|certified_stock|bounds|blind_pilot)\b(?!\s*\()/g)].map(m=>m[0]))];console.log("Private-looking placement accesses",JSON.stringify(hits));
