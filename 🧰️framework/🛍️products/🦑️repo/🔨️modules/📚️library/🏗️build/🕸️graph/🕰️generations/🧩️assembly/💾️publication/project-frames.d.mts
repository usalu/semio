type ProjectFrame = {neighbors:string[];offset?:number;length?:number};

/** 🗂️ Records authenticated owner neighbors and member byte windows within a fixed budget. */
export declare function projectFrameIndexV1(owners:Readonly<Record<string,unknown>>,maximum:number,signal?:AbortSignal):{
 visit(fragment:{name:string;edges:readonly {target:string}[]}):void;
 member(name:string,offset:number,length:number):void;
 readonly value:Readonly<Record<string,ProjectFrame>>|undefined;
};
