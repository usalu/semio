export default {
  esbuild: { jsx: "automatic" },
  test: {
    environment: "jsdom",
    setupFiles: ["./🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts"],
    include: [
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/🟦️.tsx",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/open.test.tsx",
      "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/ownership.test.tsx"
    ]
  }
};
