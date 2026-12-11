import type { IncomingMessage, ServerResponse } from "node:http";
import { closeSync, fstatSync, statSync, createReadStream } from "node:fs";
import { pipeline } from "node:stream";
import { gzipEligibleV1, gzipSiblingReadyV1, gzipSiblingSizeV1 } from "./🗜️gzip/🟦️.ts";

export function contentTypeForStaticDirAsset(filePath: string): string | undefined {
  if (filePath.endsWith(".js") || filePath.endsWith(".mjs")) {
    return "text/javascript";
  }
  if (filePath.endsWith(".wasm")) {
    return "application/wasm";
  }
  if (filePath.endsWith(".json")) {
    return "application/json";
  }
  if (filePath.endsWith(".png")) {
    return "image/png";
  }
  if (filePath.endsWith(".jpg") || filePath.endsWith(".jpeg")) {
    return "image/jpeg";
  }
  if (filePath.endsWith(".pdf")) {
    return "application/pdf";
  }
  if (filePath.endsWith(".svg")) {
    return "image/svg+xml";
  }
  return undefined;
}

/** 🧬️ A request URL that names its content (`?h=<digest>`) can be cached forever: the digest changes with the bytes. */
function contentAddressed(url: string | undefined): boolean {
  return url !== undefined && /[?&]h=[0-9a-f]{16,}(?:&|$)/u.test(url);
}

/** 🏷️ Serves one file with HTTP validators: a weak `ETag` from its size and nanosecond mtime, `Last-Modified`,
 * `Content-Length` and `Cache-Control: no-cache` (always revalidate — a restage rewrites files in place). A request whose
 * `If-None-Match` names the current tag (weak comparison, RFC 9110 §13.1.2), or — without one — whose `If-Modified-Since`
 * is not older than the file, is answered `304` with no body; `HEAD` gets the headers only.
 *
 * 🐛️ Without validators every reload of `s` re-downloaded every staged descriptor, the 8 MB guest font pack and every
 * component core module in full (measured: 15.7 MB of descriptors + 8.4 MB of fonts per warm reload, ticket 26/09/23 F2);
 * with them an unchanged file costs one `304`.
 *
 * 🪟️ The body streams through `pipeline`, so the file handle closes the moment the response ends, errors or the client
 * drops: a bare `pipe` leaves the source open (paused on backpressure) after an aborted download, and on Windows an open
 * handle inside a directory blocks its rename — a republication swapping a served module directory failed with `EPERM`.
 *
 * 🗜️ A large wasm, script, json or binary asked by a client that accepts gzip is answered from its gzip sibling (see `gzipSiblingV1`):
 * the 383 MB FEM component core travels as 75-90 MB, with its own validator (`-gz`) and `Vary: Accept-Encoding`; the first request of a revision is answered plain while the sibling is made in the background, so no load ever waits for a compression. A request that names its
 * content (`?h=`) is cacheable forever, which keeps the bytes and the browser's compiled-code cache across reloads. */
export function serveFileWithValidatorsV1(req: IncomingMessage, res: ServerResponse, filePath: string, contentType: string | undefined, openFile?: (path: string) => number | undefined): void {
  let fd = openFile?.(filePath);
  if (openFile && fd === undefined) {
    res.statusCode = 404;
    res.end();
    return;
  }
  try {
    const stats = fd === undefined ? statSync(filePath, { bigint: true }) : fstatSync(fd, { bigint: true });
    const plainTag = `W/"${stats.size.toString(16)}-${stats.mtimeNs.toString(16)}"`;
    const modifiedSeconds = Number(stats.mtimeMs / 1000n);
    const eligible = fd === undefined && gzipEligibleV1(filePath, stats.size, req.headers["accept-encoding"]);
    const sibling = eligible ? gzipSiblingReadyV1(filePath, stats.size, stats.mtimeNs) : undefined;
    const tag = sibling === undefined ? plainTag : plainTag.replace(/"$/u, '-gz"');
    res.setHeader("ETag", tag);
    res.setHeader("Last-Modified", new Date(modifiedSeconds * 1000).toUTCString());
    res.setHeader("Cache-Control", contentAddressed(req.url) ? "public, max-age=31536000, immutable" : "no-cache");
    if (contentType) res.setHeader("Content-Type", contentType);
    if (eligible) res.setHeader("Vary", "Accept-Encoding");
    const matches = req.headers["if-none-match"];
    const since = req.headers["if-modified-since"];
    const opaque = (value: string): string => value.trim().replace(/^W\//u, "");
    const notModified =
      typeof matches === "string"
        ? matches.split(",").some((candidate) => candidate.trim() === "*" || opaque(candidate) === opaque(tag))
        : typeof since === "string" && Number.isFinite(Date.parse(since)) && Math.floor(Date.parse(since) / 1000) >= modifiedSeconds;
    if (notModified) {
      res.statusCode = 304;
      res.end();
      return;
    }
    if (sibling !== undefined) {
      res.setHeader("Content-Encoding", "gzip");
      res.setHeader("Content-Length", gzipSiblingSizeV1(sibling).toString());
      if (req.method === "HEAD") {
        res.end();
        return;
      }
      pipeline(createReadStream(sibling), res, () => undefined);
      return;
    }
    res.setHeader("Content-Length", stats.size.toString());
    if (req.method === "HEAD") {
      res.end();
      return;
    }
    const stream = createReadStream(filePath, fd === undefined ? undefined : { fd });
    fd = undefined;
    pipeline(stream, res, () => undefined);
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}
