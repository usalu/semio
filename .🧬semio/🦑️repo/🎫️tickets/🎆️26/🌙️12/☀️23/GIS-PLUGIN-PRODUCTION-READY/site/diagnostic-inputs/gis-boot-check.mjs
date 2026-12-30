/* ✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/🧩️boot.ts */
import { composeSpecificOsCatalogV1 } from "@semio-tech/s-dev-catalog-ts";
import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import { GIS_INFERENCE_PRESENTATION_V1 } from "@semio-tech/gis-gismap-js/inference/presentation";

/* ✏️s/🧑‍💻dev/🚀️entry/📴️lifetime/🟦️.ts */
function onDocumentExit(target, dispose) {
  const remove = () => target.removeEventListener("pagehide", hide);
  const hide = (event) => {
    if (event.persisted)
      return;
    remove();
    dispose();
  };
  target.addEventListener("pagehide", hide);
  return remove;
}
async function mountWhileDocumentActive(target, mount) {
  const operation = new AbortController;
  const dispose = () => operation.abort();
  const detach = onDocumentExit(target, dispose);
  operation.signal.addEventListener("abort", detach, { once: true });
  try {
    const mounted = await mount(operation.signal);
    if (operation.signal.aborted)
      mounted.dispose();
    else
      operation.signal.addEventListener("abort", () => mounted.dispose(), { once: true });
    return { dispose };
  } catch (error) {
    dispose();
    throw error;
  }
}

/* ✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/🧩️boot.ts */
import { bootFrameworkOsDev } from "@semio-tech/framework-os-dev";
/* ✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json */
var stdio_format_claims_default = {
  schema: "semio.stdio.format-claims/v1",
  formats: [
    {
      kindId: "s.stdio.las.standard.1-0.representation.document",
      shortId: "las",
      aliases: [],
      mimes: [
        "application/vnd.las"
      ],
      extensions: [
        ".las"
      ],
      artifactRef: "s.stdio.las@1.0/*"
    },
    {
      kindId: "s.stdio.html.standard.5.representation.document",
      shortId: "html",
      aliases: [],
      mimes: [
        "text/html"
      ],
      extensions: [
        ".html",
        ".htm"
      ],
      artifactRef: "s.stdio.html@5/*"
    },
    {
      kindId: "s.stdio.epw.standard.energyplus.representation.document",
      shortId: "epw",
      aliases: [],
      mimes: [],
      extensions: [
        ".epw"
      ],
      artifactRef: "s.stdio.epw@energyplus/*"
    },
    {
      kindId: "s.stdio.zip.standard.2-0.representation.document",
      shortId: "zip",
      aliases: [],
      mimes: [
        "application/zip"
      ],
      extensions: [
        ".zip"
      ],
      artifactRef: "s.stdio.zip@2.0/*"
    },
    {
      kindId: "s.stdio.gif.standard.89a.representation.document",
      shortId: "gif",
      aliases: [],
      mimes: [
        "image/gif"
      ],
      extensions: [
        ".gif"
      ],
      artifactRef: "s.stdio.gif@89a/*",
      revisions: [
        {
          kindId: "s.stdio.gif.standard.89a.representation.document",
          artifactRef: "s.stdio.gif@89a/*",
          sniff: {
            window: 6,
            contains: [
              "GIF89a"
            ]
          }
        },
        {
          kindId: "s.stdio.gif.standard.87a.representation.document",
          artifactRef: "s.stdio.gif@87a/*",
          sniff: {
            window: 6,
            contains: [
              "GIF87a"
            ]
          }
        }
      ]
    },
    {
      kindId: "s.stdio.mp4.standard.isobmff.representation.document",
      shortId: "mp4",
      aliases: [],
      mimes: [
        "video/mp4"
      ],
      extensions: [
        ".mp4"
      ],
      artifactRef: "s.stdio.mp4@isobmff/*"
    },
    {
      kindId: "s.stdio.svg.standard.1-1.representation.document",
      shortId: "svg",
      aliases: [],
      mimes: [
        "image/svg+xml"
      ],
      extensions: [
        ".svg"
      ],
      artifactRef: "s.stdio.svg@1.1/*"
    },
    {
      kindId: "s.stdio.mp3.standard.mpeg1-layer3.representation.document",
      shortId: "mp3",
      aliases: [],
      mimes: [
        "audio/mpeg"
      ],
      extensions: [
        ".mp3"
      ],
      artifactRef: "s.stdio.mp3@mpeg1-layer3/*"
    },
    {
      kindId: "s.stdio.ifc.standard.4.representation.document",
      shortId: "ifc",
      aliases: [],
      mimes: [
        "application/x-ifc"
      ],
      extensions: [
        ".ifc"
      ],
      artifactRef: "s.stdio.ifc@4/*",
      revisions: [
        {
          kindId: "s.stdio.ifc.standard.4.representation.document",
          artifactRef: "s.stdio.ifc@4/*",
          sniff: {
            window: 4096,
            contains: [
              "'IFC4'"
            ]
          }
        },
        {
          kindId: "s.stdio.ifc.standard.2x3.representation.document",
          artifactRef: "s.stdio.ifc@2x3/*",
          sniff: {
            window: 4096,
            contains: [
              "'IFC2X3'"
            ]
          }
        },
        {
          kindId: "s.stdio.ifc.standard.4x3.representation.document",
          artifactRef: "s.stdio.ifc@4x3/*",
          sniff: {
            window: 4096,
            contains: [
              "'IFC4X3"
            ]
          }
        }
      ]
    },
    {
      kindId: "s.stdio.bcf.standard.2-1.representation.document",
      shortId: "bcfzip",
      aliases: [],
      mimes: [
        "application/vnd.bcf+xml"
      ],
      extensions: [
        ".bcfzip"
      ],
      artifactRef: "s.stdio.bcf@2.1/*"
    },
    {
      kindId: "s.stdio.binary.standard.raw.representation.document",
      shortId: "bin",
      aliases: [],
      mimes: [
        "application/octet-stream"
      ],
      extensions: [
        ".bin"
      ],
      artifactRef: "s.stdio.binary@raw/*"
    },
    {
      kindId: "s.stdio.csv.standard.rfc4180.representation.document",
      shortId: "csv",
      aliases: [],
      mimes: [
        "text/csv"
      ],
      extensions: [
        ".csv"
      ],
      artifactRef: "s.stdio.csv@rfc4180/*"
    },
    {
      kindId: "s.stdio.step.standard.ap214.representation.document",
      shortId: "step",
      aliases: [],
      mimes: [
        "model/step"
      ],
      extensions: [
        ".step",
        ".stp"
      ],
      artifactRef: "s.stdio.step@ap214/*"
    },
    {
      kindId: "s.stdio.tsv.standard.iana.representation.document",
      shortId: "tsv",
      aliases: [],
      mimes: [
        "text/tab-separated-values"
      ],
      extensions: [
        ".tsv"
      ],
      artifactRef: "s.stdio.tsv@iana/*"
    },
    {
      kindId: "s.stdio.xlsx.standard.ecma-376.representation.document",
      shortId: "xlsx",
      aliases: [],
      mimes: [
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
      ],
      extensions: [
        ".xlsx"
      ],
      artifactRef: "s.stdio.xlsx@ecma-376/*",
      package: {
        mainPartContentTypes: [
          "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"
        ],
        dialects: [
          {
            artifactRef: "s.stdio.xlsx@ecma-376/strict",
            namespace: "http://purl.oclc.org/ooxml/spreadsheetml/main"
          },
          {
            artifactRef: "s.stdio.xlsx@ecma-376/transitional",
            namespace: "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
          }
        ]
      }
    },
    {
      kindId: "s.stdio.pdf.standard.1-7.representation.document",
      shortId: "pdf",
      aliases: [],
      mimes: [
        "application/pdf"
      ],
      extensions: [
        ".pdf"
      ],
      artifactRef: "s.stdio.pdf@1.7/*",
      revisions: [
        {
          kindId: "s.stdio.pdf.standard.1-7.representation.document",
          artifactRef: "s.stdio.pdf@1.7/*",
          sniff: null
        },
        {
          kindId: "s.stdio.pdf.standard.1-4.representation.document",
          artifactRef: "s.stdio.pdf@1.4/*",
          sniff: null
        }
      ]
    },
    {
      kindId: "s.stdio.idml.standard.8-0.representation.document",
      shortId: "idml",
      aliases: [],
      mimes: [
        "application/vnd.adobe.indesign-idml-package"
      ],
      extensions: [
        ".idml"
      ],
      artifactRef: "s.stdio.idml@8.0/*"
    },
    {
      kindId: "s.stdio.docx.standard.ecma-376.representation.document",
      shortId: "docx",
      aliases: [],
      mimes: [
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
      ],
      extensions: [
        ".docx"
      ],
      artifactRef: "s.stdio.docx@ecma-376/*"
    },
    {
      kindId: "s.stdio.md.standard.commonmark.representation.document",
      shortId: "md",
      aliases: [],
      mimes: [
        "text/markdown"
      ],
      extensions: [
        ".md",
        ".markdown"
      ],
      artifactRef: "s.stdio.md@commonmark/*"
    },
    {
      kindId: "s.stdio.xml.standard.1-0.representation.document",
      shortId: "xml",
      aliases: [],
      mimes: [
        "application/xml"
      ],
      extensions: [
        ".xml"
      ],
      artifactRef: "s.stdio.xml@1.0/*"
    },
    {
      kindId: "s.stdio.png.standard.1-2.representation.document",
      shortId: "png",
      aliases: [],
      mimes: [
        "image/png"
      ],
      extensions: [
        ".png"
      ],
      artifactRef: "s.stdio.png@1.2/*"
    },
    {
      kindId: "s.stdio.jpg.standard.jfif-1-01.representation.document",
      shortId: "jpg",
      aliases: [],
      mimes: [
        "image/jpeg"
      ],
      extensions: [
        ".jpg",
        ".jpeg"
      ],
      artifactRef: "s.stdio.jpg@jfif-1.01/*"
    },
    {
      kindId: "s.stdio.avi.standard.1-0.representation.document",
      shortId: "avi",
      aliases: [],
      mimes: [
        "video/x-msvideo"
      ],
      extensions: [
        ".avi"
      ],
      artifactRef: "s.stdio.avi@1.0/*"
    },
    {
      kindId: "s.stdio.pptx.standard.ecma-376.representation.document",
      shortId: "pptx",
      aliases: [],
      mimes: [
        "application/vnd.openxmlformats-officedocument.presentationml.presentation"
      ],
      extensions: [
        ".pptx"
      ],
      artifactRef: "s.stdio.pptx@ecma-376/*"
    },
    {
      kindId: "s.stdio.wav.standard.riff-pcm.representation.document",
      shortId: "wav",
      aliases: [],
      mimes: [
        "audio/wav"
      ],
      extensions: [
        ".wav"
      ],
      artifactRef: "s.stdio.wav@riff-pcm/*"
    },
    {
      kindId: "s.stdio.txt.standard.utf-8.representation.document",
      shortId: "txt",
      aliases: [],
      mimes: [
        "text/plain"
      ],
      extensions: [
        ".txt"
      ],
      artifactRef: "s.stdio.txt@utf-8/*"
    },
    {
      kindId: "s.stdio.stl.standard.ascii.representation.document",
      shortId: "stl",
      aliases: [],
      mimes: [
        "model/stl"
      ],
      extensions: [
        ".stl"
      ],
      artifactRef: "s.stdio.stl@ascii/*"
    },
    {
      kindId: "s.stdio.dwg.standard.ac1024.representation.document",
      shortId: "dwg",
      aliases: [],
      mimes: [
        "image/vnd.dwg"
      ],
      extensions: [
        ".dwg"
      ],
      artifactRef: "s.stdio.dwg@ac1024/*",
      revisions: [
        {
          kindId: "s.stdio.dwg.standard.ac1024.representation.document",
          artifactRef: "s.stdio.dwg@ac1024/*",
          sniff: {
            window: 6,
            contains: [
              "AC1024"
            ]
          }
        },
        {
          kindId: "s.stdio.dwg.standard.ac1018.representation.document",
          artifactRef: "s.stdio.dwg@ac1018/*",
          sniff: {
            window: 6,
            contains: [
              "AC1018"
            ]
          }
        }
      ]
    },
    {
      kindId: "s.stdio.dxf.standard.r12.representation.document",
      shortId: "dxf",
      aliases: [],
      mimes: [
        "image/vnd.dxf"
      ],
      extensions: [
        ".dxf"
      ],
      artifactRef: "s.stdio.dxf@r12/*"
    },
    {
      kindId: "s.stdio.tiff.standard.6-0.representation.document",
      shortId: "tiff",
      aliases: [],
      mimes: [
        "image/tiff"
      ],
      extensions: [
        ".tiff",
        ".tif"
      ],
      artifactRef: "s.stdio.tiff@6.0/*"
    },
    {
      kindId: "s.stdio.deflate.standard.rfc1950.representation.document",
      shortId: "zz",
      aliases: [],
      mimes: [
        "application/zlib"
      ],
      extensions: [
        ".zz"
      ],
      artifactRef: "s.stdio.deflate@rfc1950/*"
    },
    {
      kindId: "s.stdio.obj.standard.3-0.representation.document",
      shortId: "obj",
      aliases: [],
      mimes: [
        "model/obj"
      ],
      extensions: [
        ".obj"
      ],
      artifactRef: "s.stdio.obj@3.0/*"
    },
    {
      kindId: "s.stdio.gltf.standard.2-0.representation.document",
      shortId: "gltf",
      aliases: [],
      mimes: [
        "model/gltf+json"
      ],
      extensions: [
        ".gltf"
      ],
      artifactRef: "s.stdio.gltf@2.0/*"
    },
    {
      kindId: "s.stdio.gltf.standard.2-0.representation.binary",
      shortId: "glb",
      aliases: [],
      mimes: [
        "model/gltf-binary"
      ],
      extensions: [
        ".glb"
      ],
      artifactRef: "s.stdio.gltf@2.0/*"
    },
    {
      kindId: "s.stdio.ply.standard.1-0.representation.document",
      shortId: "ply",
      aliases: [],
      mimes: [
        "model/ply"
      ],
      extensions: [
        ".ply"
      ],
      artifactRef: "s.stdio.ply@1.0/*"
    },
    {
      kindId: "s.stdio.json.standard.rfc8259.representation.document",
      shortId: "json",
      aliases: [],
      mimes: [
        "application/json"
      ],
      extensions: [
        ".json"
      ],
      artifactRef: "s.stdio.json@rfc8259/*"
    },
    {
      kindId: "s.stdio.semio.standard.v1.representation.document",
      shortId: "semio",
      aliases: [],
      mimes: [
        "application/vnd.semio"
      ],
      extensions: [
        ".semio"
      ],
      artifactRef: "s.stdio.semio@v1/*"
    },
    {
      kindId: "s.stdio.bmp.standard.v3.representation.document",
      shortId: "bmp",
      aliases: [],
      mimes: [
        "image/bmp"
      ],
      extensions: [
        ".bmp"
      ],
      artifactRef: "s.stdio.bmp@v3/*"
    }
  ],
  excluded: [
    {
      artifact: "idf",
      reason: "no owner editor in the editor-catalog fixture"
    }
  ]
};

/* ✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🟦️.ts */
var formats = stdio_format_claims_default.formats;
var owners = new Map(formats.flatMap((format) => [[format.kindId, format.artifactRef], ...(format.revisions ?? []).map((revision) => [revision.kindId, revision.artifactRef])]));
var revisions = new Map(formats.map((format) => [format.kindId, (format.revisions ?? []).flatMap((revision) => revision.sniff === null ? [] : [{ kindId: revision.kindId, window: revision.sniff.window, contains: revision.sniff.contains }])]));
var packages = new Map(formats.flatMap((format) => format.package === undefined ? [] : [[format.kindId, format.package]]));
var S_FORMAT_CATALOG_V1 = Object.freeze({
  descriptors: () => formats,
  artifactRefOf: (kindId) => owners.get(kindId),
  revisionsOf: (kindId) => revisions.get(kindId) ?? [],
  packageOf: (kindId) => packages.get(kindId)
});

/* ✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/🧩️boot.ts */
async function bootGisDevelopment(surfaceSessionFactories = []) {
  return mountWhileDocumentActive(window, (signal) => {
    const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => signal.aborted, progress: (event) => window.dispatchEvent(new CustomEvent("semio:catalog-progress", { detail: event })) };
    const variant = import.meta.env.VITE_SEMIO_PLUGIN;
    if (typeof variant !== "string" || !variant)
      throw new Error("Specific Dev entry requires its explicit selected variant");
    return bootFrameworkOsDev({ variant, admission, formatCatalog: S_FORMAT_CATALOG_V1, catalogRows: composeSpecificOsCatalogV1(window.location.href, admission, variant === "s" ? PLAYGROUND_SESSION : undefined).rows, brands: [], documentServices: [GIS_INFERENCE_PRESENTATION_V1], backboneWorkerFactory: () => new Worker(new URL("../\uD83E\uDDE9️service-composition/\uD83D\uDC77️worker/\uD83D\uDFE6️.ts", import.meta.url), { type: "module" }), surfaceSessionFactories });
  });
}
export {
  bootGisDevelopment
};
