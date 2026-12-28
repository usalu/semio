/** 🖼️ This preview takes no pictures: its core stops the program on importing one, so none is ever sent to it. */
const PICTURE_NAME = /\.(png|jpe?g|gif|webp|bmp|avif|tiff?|heic|ico)$/i;
const CAD_NAME = /\.(dxf|dwg)$/i;
const CARRIER = /\.(svg|json|pdf)$|svg|json|pdf/i;
const PICTURE_CONTENT = /<(?:[\w-]+:)?(?:image|feImage)[\s/>]|data:image\/|"kind"\s*:\s*"image"|\/Subtype\s*\/Image/;

/** 🔎️ Whether a drawing text, document or markup holds a picture. */
export const carriesPictureV1 = (text: string): boolean => PICTURE_CONTENT.test(text);

/** 🔎️ Whether a file is a picture or holds one. The ending decides first: CAD drawings are typed `image/vnd.dxf` and `image/vnd.dwg` on Linux. */
export async function pictureFileV1(file: File): Promise<boolean> {
  if (CAD_NAME.test(file.name)) return false;
  if ((file.type.startsWith("image/") && file.type !== "image/svg+xml") || PICTURE_NAME.test(file.name)) return true;
  return (CARRIER.test(file.type) || CARRIER.test(file.name)) && carriesPictureV1(await file.text());
}

/** 🚧️ The files without pictures; `refused` hears of each one left out. */
export async function withoutPicturesV1(files: readonly File[], refused: (file: File) => void): Promise<File[]> {
  const kept: File[] = [];
  for (const file of files) {
    if (await pictureFileV1(file)) refused(file);
    else kept.push(file);
  }
  return kept;
}
