/** 🧭️ A cold native bin link of a declared peak class is priced at that measured peak, not at the generic final-link budget. */
import{expect,test}from"bun:test";
import{ADMISSION_POLICY_V1,predictPeakBytesV1,recordedUnitPeakBytesV1,unitBudgetMegabytesV1}from"../../🟦️.ts";

const mebi=1048576;
const packer={package:"semio-framework-canvas-font-assets",crate:"pack_typst_font_assets",crateTypes:["bin"]};
const key="semio-framework-canvas-font-assets@pack_typst_font_assets|host|prototype+lto-off+cgu-256|bin";

test("the font asset packer has a declared class of 114 MB",()=>{
 expect(recordedUnitPeakBytesV1(packer)).toBe(114*mebi);
});

test("its cold forecast fits a 768 MB grant while an undeclared bin is still priced at the final budget",()=>{
 const declared=predictPeakBytesV1([recordedUnitPeakBytesV1(packer)!],{kloc:0,component:null});
 expect(declared).toBeLessThan(768*mebi);
 expect(unitBudgetMegabytesV1(ADMISSION_POLICY_V1.unitCeiling,key)).toBeGreaterThanOrEqual(4096);
 expect(recordedUnitPeakBytesV1({...packer,crate:"undeclared"})).toBeUndefined();
});
