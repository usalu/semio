export type FileKindV1=Readonly<{description:string;mime:string;extension:`.${string}`}>;
type PickerHost=Readonly<{document:Document;showSaveFilePicker?:(options:unknown)=>Promise<{createWritable():Promise<{write(data:Blob):Promise<void>;close():Promise<void>;abort():Promise<void>}>}>;showOpenFilePicker?:(options:unknown)=>Promise<readonly {getFile():Promise<File>}[]>}>;

const cancelled=(error:unknown):boolean=>(error as {name?:string}|null)?.name==="AbortError";
/** 🧩️ Whether a browser's pickers take an extension: a dot, then letters, digits, `+` and `.`, not ending in a dot, at most
 * 16 characters. A picker given any other one opens nothing. @see https://wicg.github.io/file-system-access/#valid-suffix-code-point */
export const pickerExtensionV1=(extension:string):boolean=>/^\.[A-Za-z0-9+.]{0,15}$/.test(extension)&&!extension.endsWith(".");
/** 🗂️ The picker types of `kinds`; none, so that the picker offers every file, when one of them has an extension it refuses. */
export const pickerTypesV1=(kinds:readonly FileKindV1[])=>kinds.every(kind=>pickerExtensionV1(kind.extension))?{types:kinds.map(kind=>({description:kind.description,accept:{[kind.mime]:[kind.extension]}}))}:{};

/** 💾️ Saves bytes as a real file: the save picker where the browser has one, a download elsewhere. `false` when the person cancelled.
 * @see https://developer.mozilla.org/docs/Web/API/Window/showSaveFilePicker */
export async function saveBrowserFileV1(host:PickerHost,name:string,bytes:Uint8Array,kind:FileKindV1):Promise<boolean>{
 const blob=new Blob([bytes as Uint8Array<ArrayBuffer>],{type:kind.mime}),file=name.endsWith(kind.extension)?name:name+kind.extension;
 if(host.showSaveFilePicker){
  let target;
  try{target=await host.showSaveFilePicker({suggestedName:file,...pickerTypesV1([kind])});}catch(error){if(cancelled(error))return false;console.warn("[os-shell] the save picker did not open",error);}
  if(target){
   const writable=await target.createWritable();
   try{await writable.write(blob);await writable.close();}catch(error){await writable.abort().catch(()=>undefined);throw error;}
   return true;
  }
 }
 const address=URL.createObjectURL(blob),link=host.document.createElement("a");
 link.href=address;link.download=file;host.document.body.append(link);link.click();link.remove();
 setTimeout(()=>URL.revokeObjectURL(address),60_000);
 return true;
}

/** 📂️ Reads one real file the person chose: the open picker where the browser has one, an upload field elsewhere. `null` when the person cancelled. */
export async function openBrowserFileV1(host:PickerHost,kinds:readonly FileKindV1[]):Promise<Readonly<{name:string;bytes:Uint8Array}>|null>{
 let file:File|undefined,picked;
 if(host.showOpenFilePicker){
  try{picked=await host.showOpenFilePicker({multiple:false,...pickerTypesV1(kinds)});}catch(error){if(cancelled(error))return null;console.warn("[os-shell] the open picker did not open",error);}
 }
 if(picked)file=await picked[0]?.getFile();
 else file=await new Promise<File|undefined>(resolve=>{
  const input=host.document.createElement("input");
  input.type="file";input.accept=kinds.map(kind=>kind.extension).join(",");
  input.addEventListener("change",()=>resolve(input.files?.[0]),{once:true});input.addEventListener("cancel",()=>resolve(undefined),{once:true});
  input.click();
 });
 return file===undefined?null:{name:file.name,bytes:new Uint8Array(await file.arrayBuffer())};
}
