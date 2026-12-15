import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{nativeImageAsifSupportedV1,nativeImageDarwinMajorV1,nativeImageIsAsifFileV1}from"../🪶️sparse/🔶️asif/🟦️.ts";
/** 🪪️ The authored protocol of the backing identity of a fixed native image.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_BACKING_V1=schema.definitions.Protocol.const;
/** 🪪️ The format of the backing file of a fixed image: a constant-size `raw` file or a sparse `asif` container. */
export type NativeImageBackingFormatV1=(typeof NATIVE_IMAGE_BACKING_V1.formats)[number];
/** 🪪️ The identity facts a creator or receiver keeps of a backing: its declared `format` and, only for `raw`, its exact byte `size`. */
export type NativeImageBackingDeclarationV1=Readonly<{format?:string;size?:number|bigint}>;
/** 🪪️ The format the policy of a host asks for new fixed images: ASIF where the platform gate of {@link nativeImageAsifSupportedV1} admits it, else raw. Pure. */
export const nativeImageBackingFormatPolicyV1=(platform:string=process.platform,darwinMajor:number=nativeImageDarwinMajorV1()):NativeImageBackingFormatV1=>nativeImageAsifSupportedV1(platform,darwinMajor)?"asif":"raw";
/** 🪪️ The format of an existing backing file, read once from its header (`shdw` is ASIF). */
export const nativeImageBackingFormatOfFileV1=(path:string):NativeImageBackingFormatV1=>nativeImageIsAsifFileV1(path)?"asif":"raw";
/** 🪪️ Whether the byte size of a backing file still matches its declaration: a raw file (or any plain file, which declares no format) must keep its exact size, an ASIF container is identified by its header and its logical capacity, so its file size takes no part. Pure. */
export const nativeImageBackingSizeAdmittedV1=(declared:NativeImageBackingDeclarationV1,actual:number|bigint):boolean=>declared.format==="asif"||declared.size!==undefined&&BigInt(declared.size)===BigInt(actual);
/** 🪪️ The format a receipt declares: the schema default `raw` when the field is absent (every image born before ASIF), `undefined` for anything that is no format. Pure. */
export const nativeImageBackingFormatDeclaredV1=(receipt:NativeImageBackingDeclarationV1):NativeImageBackingFormatV1|undefined=>receipt.format===undefined?"raw":receipt.format==="raw"||receipt.format==="asif"?receipt.format:undefined;
/** 🪪️ Whether an image file is the backing its receipt declares: its header gives the declared format and its size obeys {@link nativeImageBackingSizeAdmittedV1}. A receipt that carries a size beside the ASIF format, or lacks it beside raw, declares nothing coherent. */
export const nativeImageBackingMatchesReceiptV1=(receipt:NativeImageBackingDeclarationV1,image:Readonly<{path:string;size:number|bigint}>):boolean=>{const format=nativeImageBackingFormatDeclaredV1(receipt);return format!==undefined&&(format==="asif")===(receipt.size===undefined)&&format===nativeImageBackingFormatOfFileV1(image.path)&&nativeImageBackingSizeAdmittedV1({...receipt,format},image.size);};
/** 🪪️ The receipt fields that declare a backing: `format`, and the exact `size` only for a raw file. Pure. */
export const nativeImageBackingReceiptFieldsV1=(format:NativeImageBackingFormatV1,size:number):Readonly<{format:NativeImageBackingFormatV1;size?:number}>=>Object.freeze(format==="asif"?{format}:{format,size});
/** 🪪️ Whether the declared format of an image differs from the policy of the host, which is the declared lifecycle event `backing-format-rebirth`: the image is retired whole at its next quiescent moment and born again empty in the policy format, because every cache in it is rebuildable. Pure. */
export const nativeImageBackingRebirthDueV1=(declared:string|undefined,policy:NativeImageBackingFormatV1):boolean=>(declared??"raw")!==policy;
