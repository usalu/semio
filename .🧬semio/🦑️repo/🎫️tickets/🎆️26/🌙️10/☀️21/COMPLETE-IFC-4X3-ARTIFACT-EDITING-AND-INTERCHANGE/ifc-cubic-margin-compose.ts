/** 📐 Directed binary64 composition of numeric and source-decimal bounds. */
const view=new DataView(new ArrayBuffer(8));
function down(value:number):number{if(!(value>0))return 0;view.setFloat64(0,value,false);view.setBigUint64(0,view.getBigUint64(0,false)-1n,false);return view.getFloat64(0,false);}
function up(value:number):number{if(value===0)return Number.MIN_VALUE;view.setFloat64(0,value,false);view.setBigUint64(0,view.getBigUint64(0,false)+1n,false);return view.getFloat64(0,false);}
/** 📉 Reserves a strictly conservative binary64 budget for the numerical patch error. */
export function remainingSurfaceBudget(tolerance:number,margin:number):number{if(!Number.isFinite(tolerance)||tolerance<=0||!Number.isFinite(margin)||margin<0||margin>=tolerance)throw RangeError('surface.source-margin');const budget=down(tolerance-margin);if(!(budget>0))throw RangeError('surface.source-margin');return budget;}
/** 📈 Encloses the exact sum without letting a caller exceed its reserved budget. */
export function combineSurfaceBounds(bound:number,margin:number,tolerance:number):number{const budget=remainingSurfaceBudget(tolerance,margin);if(!Number.isFinite(bound)||bound<0||bound>budget)throw RangeError('surface.numeric-bound');const sum=bound+margin;if(!Number.isFinite(sum)||sum>tolerance)throw RangeError('surface.composed-bound');const result=sum===0?0:sum===tolerance?tolerance:up(sum);if(result>tolerance)throw RangeError('surface.composed-bound');return result;}
