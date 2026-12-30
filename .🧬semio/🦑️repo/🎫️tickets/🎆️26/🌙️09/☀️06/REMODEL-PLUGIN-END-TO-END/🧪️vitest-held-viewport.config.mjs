import { resolve } from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order";
export default { test: { environment:"jsdom", include:["🟦️.test.tsx", "held-controls.test.tsx"].map(p=>resolve(root,p)), maxWorkers:1 } };
