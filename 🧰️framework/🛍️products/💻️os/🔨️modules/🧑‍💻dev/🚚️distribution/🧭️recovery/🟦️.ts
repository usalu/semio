/** 🧭️ The deep-link recovery page of a published site: the app itself with every relative URL resolved against the domain root, so the requested path survives. */
export function notFoundAppPageV1(index: string): string {
  return index.replace(/<head(\s[^>]*)?>/iu, head => `${head}\n    <base href="/" />\n    <meta name="robots" content="noindex" />`);
}
