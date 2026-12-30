import { resolve } from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
export default { test: { environment:"jsdom", include:["🧪️tests/💼️job-ledger/🟦️.ts", "🧱️elements/🧵️TaskManager/🧪️tests/🧩️component/🟦️.tsx"].map(p=>resolve(root,p)), maxWorkers:1 } };
