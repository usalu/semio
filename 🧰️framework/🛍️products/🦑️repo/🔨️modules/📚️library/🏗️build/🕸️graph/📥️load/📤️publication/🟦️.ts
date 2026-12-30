import { createHash } from "node:crypto";
import { open } from "node:fs/promises";
import { authorityObservationChunksV1 } from "../../../👁️observation/🔢️row-table/🟨️.mjs";
import { writeJsonStreamV1 } from "../../🕰️generations/🌊️json-stream/🟨️.mjs";

type Sink = (text: string) => Promise<void>;
type Authority = Readonly<{ version: number; module: unknown; membership: string; seal?: unknown }>;
type Publication = Readonly<{
  graph: unknown;
  authority: Authority;
  observations: Parameters<typeof authorityObservationChunksV1>[0];
  maximumBytes: number;
  check: () => void;
  signal?: AbortSignal;
}>;

const authorityChunkCharacters = 65536;

async function writeStagedFile(path: string, maximumBytes: number, check: () => void, produce: (send: Sink) => Promise<unknown>) {
  check();
  const file = await open(path, "wx");
  const hash = createHash("sha256");
  let bytes = 0;
  try {
    await produce(async text => {
      check();
      const chunk = Buffer.from(text);
      if (bytes + chunk.length > maximumBytes) throw Error(`Build graph cache exceeds its finite publication limit of ${maximumBytes} bytes`);
      for (let offset = 0; offset < chunk.length;) {
        const { bytesWritten } = await file.write(chunk, offset, chunk.length - offset, bytes + offset);
        if (bytesWritten <= 0) throw Error("Build graph cache write made no progress");
        offset += bytesWritten;
        check();
      }
      bytes += chunk.length;
      hash.update(chunk);
    });
  } finally { await file.close(); }
  return { bytes, digest: hash.digest("hex") };
}

/** 📤️ Stages compact graph JSON and its authority from bounded pieces. The caller owns both temporary files and publishes the pair only after this returns. */
export async function stageGraphPublicationV1(paths: { readonly graph: string; readonly authority: string }, input: Publication) {
  const { graph, authority, observations, maximumBytes, signal } = input;
  const check = () => { input.check(); signal?.throwIfAborted(); };
  const graphFile = await writeStagedFile(paths.graph, maximumBytes, check, send => writeJsonStreamV1(graph, send, { indent: 0, signal }));
  const { seal, ...head } = authority;
  const prefix = JSON.stringify({ ...head, graph: graphFile.digest, seal }).slice(0, -1) + ',"observations":';
  const observationLimit = maximumBytes - Buffer.byteLength(prefix) - 1;
  const authorityFile = await writeStagedFile(paths.authority, maximumBytes, check, async send => {
    let buffer = prefix;
    for (const part of authorityObservationChunksV1(observations, observationLimit, check)) {
      if (buffer.length + part.length >= authorityChunkCharacters) {
        await send(buffer);
        buffer = "";
      }
      buffer += part;
    }
    await send(buffer + "}");
  });
  return { graphBytes: graphFile.bytes, authorityBytes: authorityFile.bytes };
}
