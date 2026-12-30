type Witness = Readonly<{document:string;mount:string;selectionGeneration:number;revision:string;instance:number;window:string;locale:string;entity:number;name:string}>;
type Source = Witness & {records: ReadonlyArray<{id:number;name:string}>};

/** 🪪 Abstract reference model; only a trusted committed renderer may publish. */
export class PublicationOwner {
  #resident?: {identity:object; witness:Witness};
  publish(witness:Witness):object {
    const identity=Object.freeze({});
    this.#resident={identity,witness:Object.freeze({...witness})};
    return identity;
  }
  admit(identity:object,source:Source,cancelled:boolean):boolean {
    const resident=this.#resident;
    if(cancelled || !resident || identity!==resident.identity) return false;
    const witness=resident.witness;
    if(!/^[a-f0-9]{64}$/.test(witness.revision) || !witness.document || !witness.mount || !witness.window ||
       !Number.isSafeInteger(witness.selectionGeneration) || witness.selectionGeneration<0 ||
       !Number.isInteger(witness.instance) || witness.instance<0 || witness.instance>0xffffffff ||
       !Number.isSafeInteger(witness.entity) || witness.entity<1 || !["en","de"].includes(witness.locale) ||
       new TextEncoder().encode(witness.name).length>1020) return false;
    for(const key of ["document","mount","selectionGeneration","revision","instance","window","locale","entity"] as const)
      if(witness[key]!==source[key]) return false;
    const matches=source.records.filter(record=>record.id===witness.entity);
    return matches.length===1 && matches[0]!.name===witness.name;
  }
  retire():void {this.#resident=undefined;}
}
