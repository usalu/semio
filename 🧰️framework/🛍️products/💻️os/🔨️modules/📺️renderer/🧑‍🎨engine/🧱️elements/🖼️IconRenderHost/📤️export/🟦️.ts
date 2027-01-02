/** 📤️ Event-sourced host batches for rendered image downloads. */
import { localeLanguageV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
export type IconExportOutcome = "done" | "cancelled" | "failed";
export type IconExportRow = Readonly<{job:number;owner:string;label:string;total:number;completed:number;work:number;atMs:number;cancelling:boolean;stage:"rendering"|"packaging"}>;
export type IconExportEvent = Readonly<{kind:"started";job:number;owner:string;label:string;total:number;atMs:number}> | Readonly<{kind:"progressed";job:number;completed:number}> | Readonly<{kind:"worked";job:number;work:number}> | Readonly<{kind:"packaging";job:number}> | Readonly<{kind:"cancelRequested";job:number}> | Readonly<{kind:"finished";job:number;outcome:IconExportOutcome}>;

/** 📜️ Folds admitted job facts into the live task rows. */
export class IconExportLedger {
  private rows: readonly IconExportRow[] = [];
  private events: IconExportEvent[] = [];
  private lastJob = 0;
  apply(event: IconExportEvent): void {
    const row = this.rows.find(row => row.job === event.job);
    if (event.kind === "started") {
      if (!Number.isSafeInteger(event.job) || event.job <= this.lastJob || !Number.isSafeInteger(event.total) || event.total < 0 || !Number.isFinite(event.atMs)) throw new Error("Invalid image export start");
      this.lastJob = event.job;
      this.rows = [...this.rows, {job:event.job,owner:event.owner,label:event.label,total:event.total,atMs:event.atMs,completed:0,work:0,cancelling:false,stage:"rendering"}];
    } else {
      if (!row) throw new Error("Image export job is not running");
      if (event.kind === "progressed") {
        if (!Number.isSafeInteger(event.completed) || event.completed <= row.completed || event.completed > row.total || row.cancelling) throw new Error("Invalid image export progress");
        this.rows = this.rows.map(current => current === row ? {...row, completed:event.completed} : current);
      } else if (event.kind === "worked") {
        if (!Number.isFinite(event.work) || event.work < row.work || event.work > row.total || row.cancelling) throw new Error("Invalid image export work");
        this.rows = this.rows.map(current => current === row ? {...row, work:event.work} : current);
      } else if (event.kind === "packaging") {
        if (row.cancelling || row.stage !== "rendering") throw new Error("Invalid image export packaging");
        this.rows = this.rows.map(current => current === row ? {...row, stage:"packaging"} : current);
      } else if (event.kind === "cancelRequested") {
        if (row.cancelling) throw new Error("Image export is already cancelling");
        this.rows = this.rows.map(current => current === row ? {...row, cancelling:true} : current);
      } else {
        if (event.outcome === "done" && (row.completed !== row.total || row.cancelling)) throw new Error("Image export is incomplete");
        this.rows = this.rows.filter(current => current !== row);
      }
    }
    this.events.push(event);
    if (this.events.length > 256) this.events.splice(0, this.events.length - 256);
  }
  snapshot(): readonly IconExportRow[] { return this.rows; }
  log(): readonly IconExportEvent[] { return this.events.slice(); }
}
const ledger = new IconExportLedger();
const listeners = new Set<() => void>();
let nextJob = 0;
function record(event: IconExportEvent): void {
  ledger.apply(event);
  for (const listener of [...listeners]) { try { listener(); } catch(error) { console.error("Image export observer failed",error); } }
}
/** 🧵️ Reads the stable active image export task rows. */
export function iconExportJobsSnapshot(): readonly IconExportRow[] { return ledger.snapshot(); }
/** 🔔️ Subscribes to image export facts. */
export function subscribeIconExportJobs(listener: () => void): () => void { listeners.add(listener); return () => listeners.delete(listener); }
/** 🏷️ Identifies one image export in Task Manager. */
export function iconExportTaskId(job: number): string { return `export:icon#${job}`; }
/** 📖️ Reads the bounded tail of image export facts. */
export function iconExportJobLog(): readonly IconExportEvent[] { return ledger.log(); }
/** 🛑️ Requests cancellation through the job's event log. */
export function cancelIconExport(taskId: string): boolean {
  if (!taskId.startsWith("export:icon#")) return false;
  const job = Number(taskId.slice("export:icon#".length)), row = ledger.snapshot().find(row => row.job === job);
  if (!row || row.cancelling) return false;
  record({kind:"cancelRequested",job});
  return true;
}
const labels = {
  started:{en:"Rendering images — progress and cancel in Task Manager.",de:"Bilder werden gerendert — Fortschritt und Abbruch im Task-Manager."},
  done:{en:"Images exported.",de:"Bilder exportiert."},
  delivered:{en:"Exported “{file}”.",de:"„{file}“ exportiert."},
  cancelled:{en:"Image export cancelled.",de:"Bildexport abgebrochen."},
  failed:{en:"Image export failed",de:"Bildexport fehlgeschlagen"},
  approximate:{en:"Cuts use an approximate preview mesh.",de:"Die Schnitte verwenden ein angenähertes Vorschaunetz."},
  nativeBoreFallback:{en:"The exact cut was unavailable; the bore uses an analytic approximation.",de:"Der exakte Schnitt war nicht verfügbar; die Bohrung wird analytisch angenähert dargestellt."},
  dxfGroupOpacity:{en:"DXF transparency may differ where translucent group shapes overlap.",de:"Die DXF-Transparenz kann bei überlappenden Formen einer transparenten Gruppe abweichen."},
  textureMaskApproximation:{en:"Texture masks are approximate. Small openings or details may differ.",de:"Texturmasken sind angenähert. Kleine Öffnungen oder Details können abweichen."},
  copied:{en:"Drawing copied to the clipboard.",de:"Zeichnung in die Zwischenablage kopiert."},
  copyFailed:{en:"Copying the drawing failed",de:"Kopieren der Zeichnung fehlgeschlagen"},
} as const;
/** 🌐️ Resolves image export notices in the shell's explicit language. */
export function iconExportText(kind:keyof typeof labels,locale:string):string {
  const language=localeLanguageV1(locale);
  if(language!=="en"&&language!=="de")throw new Error("Unsupported image export language");
  return labels[kind][language];
}
/** 📏️ The rendering share leaves the remaining progress for packaging. */
export const ICON_EXPORT_RENDER_SHARE = 0.95;
/** 📏️ Describes delivered images in the shell's explicit language. */
export function iconExportProgressText(completed:number,total:number,locale:string,stage:IconExportRow["stage"]="rendering",work?:number):string {
  iconExportText("started",locale);
  const language=localeLanguageV1(locale);
  if(stage==="packaging") return language==="de" ? "Bilder werden verpackt" : "Packaging images";
  const label=language==="de" ? `Bild ${completed} von ${total}` : `Image ${completed} of ${total}`;
  if(work===undefined||!Number.isFinite(work)||total<=0)return label;
  const percent=new Intl.NumberFormat(language,{style:"percent",maximumFractionDigits:0}).format(Math.max(0,Math.min(1,work/total))*ICON_EXPORT_RENDER_SHARE);
  return `${label} · ${percent}`;
}
/** 🖼️ Renders a batch in order, yielding between images and withholding a cancelled image's download. A failed image is
 * reported by name at the end and does not stop the others. */
export async function runIconExportBatch<Request, Result>(
  items:readonly Readonly<{filename:string;request:Request}>[],
  host:Readonly<{owner:string;locale:()=>string;render:(request:Request,signal:AbortSignal,progress:(completed:number,total:number)=>void)=>Promise<Result>;deliver:(filename:string,result:Result)=>void;finalize?:(outcome:IconExportOutcome,reason:string|undefined,signal:AbortSignal)=>Promise<IconExportOutcome>;yieldToHost:()=>Promise<void>;announce?:(text:string,outcome?:IconExportOutcome)=>void}>
):Promise<Readonly<{outcome:IconExportOutcome;completed:number;reason?:string}>> {
  const locale=host.locale(),job=++nextJob;
  iconExportText("started",locale);
  record({kind:"started",job,owner:host.owner,label:items[0]?.filename??"",total:items.length,atMs:Date.now()});
  let completed=0, attempted=0;
  const announce=(text:string,outcome?:IconExportOutcome)=>{try{host.announce?.(text,outcome);}catch(error){console.error("Image export announcement failed",error);}};
  const cancelled=()=>ledger.snapshot().find(row=>row.job===job)?.cancelling===true;
  const finish=(outcome:IconExportOutcome,reason?:string)=>{
    record({kind:"finished",job,outcome});
    const [only]=items;
    const text=outcome==="done"&&items.length===1&&only?iconExportText("delivered",locale).replace("{file}",()=>only.filename):iconExportText(outcome,locale);
    announce(text+(reason?": "+reason:""),outcome);
    return {outcome,completed,...(reason?{reason}:{})};
  };
  try {
    announce(iconExportText("started",locale));
    const failures:string[]=[];
    for(const item of items){
      await host.yieldToHost();
      if(cancelled())return finish("cancelled");
      try {
        const controller=new AbortController();
        let active=true;
        const result=await new Promise<Result>((resolve,reject)=>{
          const unsubscribe=subscribeIconExportJobs(()=>{
            if(cancelled()){unsubscribe();controller.abort();reject(controller.signal.reason);}
          });
          Promise.resolve().then(()=>{
            controller.signal.throwIfAborted();
            return host.render(item.request,controller.signal,(part,total)=>{
              if(!active||!Number.isFinite(part)||!Number.isFinite(total)||total<=0||cancelled())return;
              const next=attempted+Math.max(0,Math.min(1,part/total));
              const row=ledger.snapshot().find(row=>row.job===job);
              if(row&&next>row.work)record({kind:"worked",job,work:next});
            });
          }).then(value=>{active=false;unsubscribe();resolve(value);},error=>{active=false;unsubscribe();reject(error);});
        });
        if(cancelled())return finish("cancelled");
        host.deliver(item.filename,result);
      } catch(error) {
        if(cancelled())return finish("cancelled");
        failures.push(item.filename+": "+(error instanceof Error?error.message:String(error)));
        attempted++; record({kind:"worked",job,work:attempted});
        continue;
      }
      attempted++; record({kind:"worked",job,work:attempted});
      completed++;
      record({kind:"progressed",job,completed});
    }
    if(cancelled())return finish("cancelled");
    const reason=failures.length>0?failures.join("; "):undefined;
    let outcome:IconExportOutcome=reason?"failed":"done";
    if(host.finalize){
      record({kind:"packaging",job});
      if(cancelled())return finish("cancelled");
      const controller=new AbortController();
      const unsubscribe=subscribeIconExportJobs(()=>{if(cancelled())controller.abort();});
      try { outcome=await host.finalize(outcome,reason,controller.signal); } finally { unsubscribe(); }
    }
    return cancelled()?finish("cancelled"):finish(outcome,outcome==="failed"?reason:undefined);
  } catch(error) {
    return cancelled()?finish("cancelled"):finish("failed",error instanceof Error?error.message:String(error));
  }
}
