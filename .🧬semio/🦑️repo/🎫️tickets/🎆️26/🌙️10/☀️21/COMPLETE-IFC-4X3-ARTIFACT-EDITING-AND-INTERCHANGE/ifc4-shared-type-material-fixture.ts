/** 🛁 Add one explicit second IFC4 type association to the original bath's material. */
export function sharedTypeMaterialFixture(original:string):string{
 const anchor="ENDSEC;\n\nEND-ISO-10303-21;",added="#999990=IFCSANITARYTERMINALTYPE('0VVVVVVVVVVVVVVVVVVVVV',#56,'Other',$,$,$,(#209),$,$,.BATH.);\n#999991=IFCRELASSOCIATESMATERIAL('1VVVVVVVVVVVVVVVVVVVVV',#56,'Other material',$,(#999990),#212);\n";
 if(original.split(anchor).length!==2)throw Error("bath fixture anchor");return original.replace(anchor,added+anchor);
}
