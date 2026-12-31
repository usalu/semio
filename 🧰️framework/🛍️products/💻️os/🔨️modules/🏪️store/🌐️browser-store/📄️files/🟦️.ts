export type FileKindV1=Readonly<{description:string;mime:string;extension:`.${string}`}>;
type PickerHost=Readonly<{document:Document;showSaveFilePicker?:(options:unknown)=>Promise<{createWritable():Promise<{write(data:Blob):Promise<void>;close():Promise<void>;abort():Promise<void>}>}>;showOpenFilePicker?:(options:unknown)=>Promise<readonly {getFile():Promise<File>}[]>}>;

const cancelled=(error:unknown):boolean=>(error as {name?:string}|null)?.name==="AbortError";
/** 🧩️ Whether a browser's pickers take an extension: a dot, then letters, digits, `+` and `.`, not ending in a dot, at most
 * 16 characters. A picker given any other one opens nothing. @see https://wicg.github.io/file-system-access/#valid-suffix-code-point */
export const pickerExtensionV1=(extension:string):boolean=>/^\.[A-Za-z0-9+.]{0,15}$/.test(extension)&&!extension.endsWith(".");
/** 🗂️ The picker types of `kinds`; none, so that the picker offers every file, when one of them has an extension it refuses. */
export const pickerTypesV1=(kinds:readonly FileKindV1[])=>kinds.every(kind=>pickerExtensionV1(kind.extension))?{types:kinds.map(kind=>({description:kind.description,accept:{[kind.mime]:[kind.extension]}}))}:{};

/** 💾️ Selects a destination on the calling gesture, then waits for prepared bytes. */
export async function savePreparedBrowserFileV1(host:PickerHost,name:string,prepare:()=>Promise<Uint8Array>,kind:FileKindV1,signal?:AbortSignal,onWrite:()=>void=()=>{}):Promise<boolean>{
 if(signal?.aborted)return false;
 const file=name.endsWith(kind.extension)?name:name+kind.extension;
 let target:Awaited<ReturnType<NonNullable<PickerHost["showSaveFilePicker"]>>>|undefined;
 if(host.showSaveFilePicker){
  try{target=await waitForBrowserFileV1(host.showSaveFilePicker({suggestedName:file,...pickerTypesV1([kind])}),signal)??undefined;}catch(error){if(cancelled(error))return false;console.warn("[os-shell] the save picker did not open",error);}
  if(signal?.aborted)return false;
 }
 const bytes=await waitForBrowserFileV1(prepare(),signal);
 if(bytes===null||signal?.aborted)return false;
 onWrite();
 const blob=new Blob([bytes as Uint8Array<ArrayBuffer>],{type:kind.mime});
 if(target){
  const writable=await target.createWritable();
  try{await writable.write(blob);await writable.close();}catch(error){await writable.abort().catch(()=>undefined);throw error;}
  return true;
 }
 const address=URL.createObjectURL(blob),link=host.document.createElement("a");
 link.href=address;link.download=file;host.document.body.append(link);link.click();link.remove();
 setTimeout(()=>URL.revokeObjectURL(address),60_000);
 return true;
}

/** 💾️ Saves already prepared bytes through the browser file port. */
export function saveBrowserFileV1(host:PickerHost,name:string,bytes:Uint8Array,kind:FileKindV1):Promise<boolean>{
 return savePreparedBrowserFileV1(host,name,()=>Promise.resolve(bytes),kind);
}

/** 🛑️ Stops waiting on a browser picker or read without accepting its late result. */
export async function waitForBrowserFileV1<T>(pending:Promise<T>,signal?:AbortSignal):Promise<T|null>{
 if(!signal)return pending;
 if(signal.aborted){void pending.catch(()=>undefined);return null;}
 return new Promise<T|null>((resolve,reject)=>{
  const abort=()=>{cleanup();resolve(null);},cleanup=()=>signal.removeEventListener("abort",abort);
  signal.addEventListener("abort",abort,{once:true});
  pending.then(value=>{cleanup();resolve(value);},error=>{cleanup();reject(error);});
  if(signal.aborted)abort();
 });
}

/** 📂️ Reads one real file the person chose: the open picker where the browser has one, an upload field elsewhere. `null` when the person cancelled. */
export async function openBrowserFileV1(host:PickerHost,kinds:readonly FileKindV1[],signal?:AbortSignal):Promise<Readonly<{name:string;bytes:Uint8Array}>|null>{
 if(signal?.aborted)return null;
 let file:File|undefined,picked:readonly {getFile():Promise<File>}[]|null|undefined;
 if(host.showOpenFilePicker){
  try{picked=await waitForBrowserFileV1(host.showOpenFilePicker({multiple:false,...pickerTypesV1(kinds)}),signal);}catch(error){if(cancelled(error))return null;console.warn("[os-shell] the open picker did not open",error);}
  if(signal?.aborted)return null;
 }
 if(picked){
  const selection=picked[0];
  if(selection)file=await waitForBrowserFileV1(selection.getFile(),signal)??undefined;
 }else{
  const input=host.document.createElement("input");
  input.type="file";input.accept=kinds.map(kind=>kind.extension).join(",");
  file=await new Promise<File|undefined>((resolve,reject)=>{
   const cleanup=()=>{input.removeEventListener("change",change);input.removeEventListener("cancel",cancel);signal?.removeEventListener("abort",cancel);input.remove();};
   const change=()=>{const chosen=input.files?.[0];cleanup();resolve(chosen);},cancel=()=>{cleanup();resolve(undefined);};
   input.addEventListener("change",change);input.addEventListener("cancel",cancel);signal?.addEventListener("abort",cancel,{once:true});
   if(signal?.aborted){cancel();return;}
   try{input.click();}catch(error){cleanup();reject(error);}
  });
 }
 if(file===undefined||signal?.aborted)return null;
 const bytes=await waitForBrowserFileV1(file.arrayBuffer(),signal);
 return bytes===null||signal?.aborted?null:{name:file.name,bytes:new Uint8Array(bytes)};
}
