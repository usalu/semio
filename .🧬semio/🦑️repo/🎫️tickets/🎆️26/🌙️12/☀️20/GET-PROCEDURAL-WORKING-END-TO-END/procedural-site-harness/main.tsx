/** 🔭️ Renders the procedural start page alone with stand-in download ports; `?social` renders the link preview picture. */
import { mountUiRoot } from "@semio-tech/ui-react/runtime";
import { bootstrapElementsSurfaceChromeDocument, initUiLocaleSync } from "@semio-tech/ui-react";
import { ProceduralSite } from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⚛️site.tsx";
import { editorDownloads } from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🚦️queue/🟦️.ts";
import { ExamplePreview } from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🖼️preview/⚛️.tsx";
import { EMBLEM_SVG, SITE_MANIFEST } from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🟦️.ts";
import "../../../../../../../../🏢️semio-tech/🎡️play/🎨️globals.css";

const query = new URLSearchParams(location.search);
const locale = query.get("lang") === "de" ? "de" : "en";
bootstrapElementsSurfaceChromeDocument(query.get("theme") === "dark" ? "dark" : "light");
document.documentElement.classList.toggle("dark", query.get("theme") === "dark");
initUiLocaleSync(locale);

const downloads = editorDownloads({
  inspect: async () => ({ generation2d: { bytes: 61_400_000, ready: false }, generation3d: { bytes: 88_200_000, ready: true } }),
  run: (_variant, progress) => (progress({ received: 21_000_000, total: 61_400_000 }), new Promise(() => {})),
});

const social = (
  <main style={{ width: 1200, height: 630, fontFamily: "system-ui, sans-serif" }} className="flex flex-col justify-between bg-background p-12">
    <div className="flex items-center gap-6">
      <span className="block size-20" dangerouslySetInnerHTML={{ __html: EMBLEM_SVG }} />
      <p className="text-6xl font-semibold">semio · Procedural</p>
    </div>
    <div className="grid grid-cols-2 gap-10">
      {SITE_MANIFEST.editors.map((editor) => (
        <figure key={editor.variant} className="m-0 border border-border p-6">
          <ExamplePreview variant={editor.variant} label={editor.name.en} />
          <figcaption className="pt-4 text-3xl">
            <span lang="en">{editor.name.en}</span> · <span lang="de">{editor.name.de}</span>
          </figcaption>
        </figure>
      ))}
    </div>
    <p className="text-2xl">procedural.semio-tech.com</p>
  </main>
);

mountUiRoot(
  document.getElementById("root")!,
  query.has("social") ? social : <ProceduralSite manifest={SITE_MANIFEST} initialLocale={locale} onLocale={initUiLocaleSync} renderEditor={() => <p>editor</p>} downloads={downloads} support={{ runtime: "full", probeGpu: async () => true }} logo={EMBLEM_SVG} />,
);
