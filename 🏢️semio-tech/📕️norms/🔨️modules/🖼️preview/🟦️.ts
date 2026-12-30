/** 🖼️ Static link previews for Norms, available before its JavaScript loads. */
import faviconDelivery from "../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🌐️favicon/🔣️.json" with { type: "json" };
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

const address = `https://${schema.definitions.Policy.const.host}/`;
const title = "semio Norms · semio Normen";
const description = "Explore DIN, Eurocode, ISO and VDI with interactive building checks. Interaktive Baunachweise mit Beispielen und 3D-Ansichten.";
const image = `${address}preview.jpg`;

const metadata = [
  `<link rel="canonical" href="${address}" />`,
  `<meta name="description" content="${description}" />`,
  '<meta property="og:type" content="website" />',
  `<meta property="og:title" content="${title}" />`,
  `<meta property="og:description" content="${description}" />`,
  `<meta property="og:url" content="${address}" />`,
  `<meta property="og:image" content="${image}" />`,
  '<meta property="og:image:type" content="image/jpeg" />',
  '<meta property="og:image:width" content="1200" />',
  '<meta property="og:image:height" content="630" />',
  '<meta property="og:image:alt" content="Example model and checks in semio Norms · Beispielmodell und Nachweise in semio Normen" />',
  '<meta name="twitter:card" content="summary_large_image" />',
].join("\n    ");

/** 📰️ Attaches the canonical metadata to the landing page and excludes the fallback from indexing. */
export function normsPageHtml(html: string, fallback = false): string {
  const head = fallback ? '<meta name="robots" content="noindex" />' : metadata;
  for (const icon of [faviconDelivery.svg, faviconDelivery.ico]) {
    html = html.replaceAll(`href="./${icon}"`, `href="/${icon}"`);
  }
  return html.replace(/<\/head>/iu, `    ${head}\n  </head>`);
}
