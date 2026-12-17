import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,writeFileSync,symlinkSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryProductsBackendSelectionV1} from "../../🟦️.ts";
import {withNativeStorageSelectionV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import cases from "./cases.json";

test("Products retains only its physical selected backing",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const directory=mkdtempSync(join(tmpdir(),"product-selection-"));try{const file=join(directory,"fixed.dmg"),target=join(directory,"target");if(row.kind==="file"||row.kind==="ambiguous")writeFileSync(file,"");if(row.kind==="ambiguous")writeFileSync(join(directory,"fixed.dir"),"");if(row.kind==="link"){writeFileSync(target,"");symlinkSync(target,file);}const oracle=db.query("select case when ?1 is not null or ?2='absent' then null when ?2 in ('link','ambiguous') then 'refused' else 'mounted-image' end as value").get(row.explicit,row.kind) as {value:string|null};expect(oracle.value).toBe(row.expect);const select=()=>withNativeStorageSelectionV1({platform:"darwin",...(row.explicit?{backend:row.explicit}:{})},()=>repositoryProductsBackendSelectionV1("products",directory));if(row.expect==="refused")expect(select).toThrow();else expect(select()?.backend??null).toBe(row.expect);}finally{rmSync(directory,{recursive:true,force:true});}}}finally{db.close();}
});
