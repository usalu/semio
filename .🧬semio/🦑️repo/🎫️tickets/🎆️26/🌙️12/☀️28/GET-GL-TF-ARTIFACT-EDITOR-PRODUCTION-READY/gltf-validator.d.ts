/** 🔬️ Test-only types for the Khronos GLB and glTF validator calls used by release smoke. */
declare module "gltf-validator" {
  export function validateBytes(bytes: Uint8Array, options: {
    format: "glb" | "gltf";
    externalResourceFunction?: (uri: string) => Promise<Uint8Array>;
  }): Promise<{
    issues: {
      numErrors: number;
      messages: { code: string; message: string; pointer?: string; severity: number }[];
    };
  }>;
}
