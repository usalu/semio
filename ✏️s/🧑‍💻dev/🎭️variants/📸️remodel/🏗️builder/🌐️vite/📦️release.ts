import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts";
import { createRemodelViteConfig } from "./🧩️common.ts";
import { remodelBrowserStoreDefinesV1 } from "./🏪️browser-store.ts";

const configure = createRemodelViteConfig(createFrameworkOsDevConfig);

export default async (...args: Parameters<typeof configure>) => {
  const config = await configure(...args);
  return { ...config, define: { ...config.define, ...remodelBrowserStoreDefinesV1(process.env) } };
};
