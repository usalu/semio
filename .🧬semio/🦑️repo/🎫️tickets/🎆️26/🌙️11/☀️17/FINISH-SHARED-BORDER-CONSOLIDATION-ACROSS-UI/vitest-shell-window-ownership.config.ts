import config from "./vitest-staged-window.config";

export default {
  ...config,
  test: { ...config.test, include: [
    ...config.test.include,
    "**/🟢️effective-mode-layout/🧪️tests/🪟️activation/🟦️.tsx",
    "**/🧪️tests/⌨️history-key-route/🟦️.ts",
    "**/🧪️tests/⌨️browser-keyboard-scope/🟦️.ts",
    "**/🧪️tests/💾️media-export-and-natural-files/🟦️.ts",
    "**/🗂️local-documents/🧪️tests/🧷️shell-wiring/🟦️.tsx",
    "**/🏛️ShellHost/🧪️tests/🔎️app-find/🟦️.tsx",
    "**/🎯️requested-utility/🧪️tests/🙋️author-choice/key-order.test.ts",
    "**/🏗️dock-assembly/🧪️tests/tool-dock-projection.test.ts",
    "**/🏗️dock-assembly/🧪️tests/tool-owner.test.ts",
    "**/🌐️World3dHost/🧪️tests/🧶️material-faults/retry-texture.test.tsx",
    "../../🔨️modules/🖼️canvas/📏️pixel-ratio/🧪️tests/pixel-ratio.test.ts",
    "../../🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/pane-mutation.test.ts",
    "../../🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🪜️tool-prompt/🟦️.tsx",
  ] },
};
