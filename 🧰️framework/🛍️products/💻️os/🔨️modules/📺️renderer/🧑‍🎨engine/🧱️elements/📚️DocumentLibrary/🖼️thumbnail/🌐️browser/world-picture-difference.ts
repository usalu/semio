import schema from "../🧬️schema/🔣️.json" with {type:"json"};
const policy = schema.definitions.WorldPolicy.const;

/** 🧪️ Refuses a picture whose pixels do not change when the model instances are masked. */
export async function pictureContainsModelV1(actual: Blob, masked: Blob, signal: AbortSignal): Promise<boolean> {
  if (signal.aborted || typeof createImageBitmap !== "function" || typeof document === "undefined") return false;
  let first: ImageBitmap | undefined, second: ImageBitmap | undefined;
  try {
    first = await createImageBitmap(actual); if (signal.aborted) return false;
    second = await createImageBitmap(masked); if (signal.aborted || first.width !== second.width || first.height !== second.height || first.width < 1 || first.height < 1 || first.width > policy.edge || first.height > policy.edge) return false;
    const canvas = document.createElement("canvas"); canvas.width = first.width; canvas.height = first.height;
    const context = canvas.getContext("2d",{willReadFrequently:true}); if (!context) return false;
    context.drawImage(first,0,0); const a = context.getImageData(0,0,first.width,first.height).data;
    context.clearRect(0,0,first.width,first.height); context.drawImage(second,0,0); const b = context.getImageData(0,0,first.width,first.height).data;
    let changed = 0;
    for (let index = 0; index < a.length; index += 4) {
      if (index % 16384 === 0 && signal.aborted) return false;
      if (Math.abs(a[index]! - b[index]!) + Math.abs(a[index+1]! - b[index+1]!) + Math.abs(a[index+2]! - b[index+2]!) + Math.abs(a[index+3]! - b[index+3]!) > policy.pixelDelta && ++changed >= policy.minimumChangedPixels) return true;
    }
    return false;
  } catch {return false;} finally {first?.close();second?.close();}
}
