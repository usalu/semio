export default {
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🖼️last-picture/🟦️.test.tsx", ...(process.env.LP_MORE ? process.env.LP_MORE.split(",") : [])],
    environment: "node",
    testTimeout: 20000,
  },
  esbuild: { jsx: "automatic" },
  server: { fs: { allow: ["/"] } },
};
