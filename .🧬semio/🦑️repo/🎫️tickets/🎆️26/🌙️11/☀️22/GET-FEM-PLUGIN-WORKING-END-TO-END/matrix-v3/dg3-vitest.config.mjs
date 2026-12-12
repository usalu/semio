import { defineConfig } from "vitest/config";
const e = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/";
export default defineConfig({ root: "C:/semio", test: { environment: "jsdom", include: [e + "🌫️marquee-abort/🟦️.ts", e + "🧲️marquee-frame/🟦️.tsx", e + "🤏️multi-touch/🟦️.tsx", e + "🧩️component/🟦️.tsx", e + "🎯️gumball-cumulative/🟦️.ts", e + "👆️engagement-pointer/🟦️.ts"], exclude: ["**/node_modules/**", ".cache/**"], testTimeout: 90000 } });
