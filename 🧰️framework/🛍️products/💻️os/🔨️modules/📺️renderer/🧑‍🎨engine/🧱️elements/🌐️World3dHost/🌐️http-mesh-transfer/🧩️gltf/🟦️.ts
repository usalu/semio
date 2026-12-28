import type { GLTFLoader } from "@semio-tech/ui-react";
import { httpWorldMeshUrl, type MeshTransfer } from "../🟦️.ts";

type Loader = InstanceType<typeof GLTFLoader>;

/** 🧩️ Routes the parser's external buffers and image downloads through the owning mesh operation. */
export function parseWorldGlb(
  loader: Loader,
  root: MeshTransfer,
  read: (url: string) => Promise<MeshTransfer>,
  signal: AbortSignal,
): ReturnType<Loader["parseAsync"]> {
  signal.throwIfAborted();
  loader.register(parser => {
    const bufferLoad = parser.fileLoader.load.bind(parser.fileLoader);
    parser.fileLoader.load = (...args) => {
      const [uri, loaded, , failed] = args;
      const url = httpWorldMeshUrl(uri, root.baseUrl);
      if (!url) return bufferLoad(...args);
      void read(url).then(({ body }) => loaded?.(body), failed);
    };

    const loadImageSource = parser.loadImageSource.bind(parser);
    parser.loadImageSource = (index, imageLoader) => {
      const originalLoad = imageLoader.load.bind(imageLoader);
      const routed = Object.create(imageLoader) as typeof imageLoader;
      routed.load = (...args) => {
        const [uri, loaded, progress, failed] = args;
        const url = httpWorldMeshUrl(uri, root.baseUrl);
        if (!url) return originalLoad(...args);
        void read(url).then(({ body, mediaType }) => {
          signal.throwIfAborted();
          const objectUrl = URL.createObjectURL(new Blob([body], { type: mediaType }));
          try {
            originalLoad(objectUrl, image => {
              URL.revokeObjectURL(objectUrl);
              loaded?.(image);
            }, progress, error => {
              URL.revokeObjectURL(objectUrl);
              failed?.(error);
            });
          } catch (error) {
            URL.revokeObjectURL(objectUrl);
            throw error;
          }
        }).catch(failed);
      };
      return loadImageSource(index, routed);
    };
    return { name: "SEMIO_owned_mesh_dependencies" };
  });
  return loader.parseAsync(root.body, root.baseUrl);
}
