import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: process.env.CAD_SEARCH_BASELINE === "1" ? [{
    name: "cad-search-baseline",
    enforce: "pre",
    transform(source, id) {
      if (!id.endsWith("/🔍️WindowSearch/🟦️.tsx")) return;
      const current = "}, [active, hasPossibles, input?.id, sessionActive]);";
      if (!source.includes(current)) throw new Error("Window Search baseline replacement did not match");
      return source.replace(current, "}, [possibles]);");
    },
  }] : [],
  test: {
    environment: "jsdom",
    globals: true,
    include: ["🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧪️owned-locale-detector-retirement/🟦️.tsx"],
    setupFiles: ["🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts"],
  },
});
