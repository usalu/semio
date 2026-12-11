/** 🔬️ Names why the memo of an owner no longer holds before the owner is derived again: how many of its rows are stale, which kinds they are and the first paths, so the next incremental step (re-derive only what a changed row feeds) rests on measured causes. Costs one more verification of rows already in memory and runs only for an owner about to be discovered.
 * @see ../🟦️.ts `observeOwnerFactsMemoizedV1` */
export type StaleRowV1={readonly kind:string;readonly path:string};

export const STALE_SAMPLE_V1=3,STALE_PATH_CHARACTERS_V1=200;

export async function staleOwnerRowsReportV1(input:{readonly owner:string;readonly source:"memo"|"checkpoint";readonly rows:readonly unknown[];readonly hold:(collect:(row:StaleRowV1)=>void)=>Promise<boolean>;readonly write:(line:string)=>void}):Promise<void>{
  const kinds:Record<string,number>={},sample:StaleRowV1[]=[];let stale=0;
  try{
    await input.hold(row=>{stale++;kinds[row.kind]=(kinds[row.kind]??0)+1;if(sample.length<STALE_SAMPLE_V1)sample.push({kind:row.kind,path:row.path.slice(0,STALE_PATH_CHARACTERS_V1)});});
  }catch{return;}
  if(stale>0)input.write("[graph-owner-stale] "+JSON.stringify({version:1,owner:input.owner,source:input.source,rows:input.rows.length,stale,kinds,sample})+"\n");
}
