import {defineConfig} from "vitest/config";
const hosts="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/";
export default defineConfig({test:{include:[hosts+"🔤️text-editor/🧪️tests/⌨️tool-keys/🟦️.tsx"],fileParallelism:false}});
