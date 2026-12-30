import {startingCoverV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️starting-cover/🟦️.ts";
import {documentLibraryTextV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx";
const locale=(window as unknown as {testLocale:string}).testLocale;let cancelled=0;
const cover=startingCoverV1({host:document,locale,words:(word,values)=>documentLibraryTextV1(locale,word,{name:"Fixture",...values}),named:true,previous:async()=>{},save:async()=>{},fresh:async()=>{},cancel:()=>{cancelled++}});
Object.assign(window,{startingFixture:{progress:cover.progress,dispose:cover,cancelled:()=>cancelled}});
