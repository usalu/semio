import { decodeGltfMeshopt } from "@semio-tech/ui-react/meshopt";

type Request = { source: ArrayBuffer; count: number; stride: number; mode: string; filter: string };
const worker = globalThis as unknown as { onmessage: ((event: MessageEvent<Request>) => void) | null; postMessage: (value: unknown, transfer: Transferable[]) => void };
worker.onmessage = event => {
  const { source, count, stride, mode, filter } = event.data;
  void decodeGltfMeshopt(new Uint8Array(source), count, stride, mode, filter).then(
    bytes => worker.postMessage({ bytes: bytes.buffer }, [bytes.buffer]),
    () => worker.postMessage({ error: "mesh-parts.compressed" }, []),
  );
};
