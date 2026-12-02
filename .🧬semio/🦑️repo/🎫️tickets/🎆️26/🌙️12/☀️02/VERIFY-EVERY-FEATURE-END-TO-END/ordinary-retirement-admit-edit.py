from pathlib import Path
root=Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage')
for path,start,end in [(root/'🧱️fixed/🟦️.ts','export async function retireNativeFixedPlatformV1(', '/** 🛡️ Executes the same canonical retirement guards'),(root/'🍎️image/🟦️.ts','export async function retireNativeImageStorageV1(', '/** 🛡️')]:
    text=path.read_text(encoding='utf-8');first=text.index(start);last=text.index(end,first);prefix,body,suffix=text[:first],text[first:last],text[last:]
    assert body.count('const admitted=readNativeImageRetirementRequestV1(request),{control}=options;')==1
    body=body.replace('const admitted=readNativeImageRetirementRequestV1(request),{control}=options;','let admitted=readNativeImageRetirementRequestV1(request);const {control}=options;')
    old='const expected=admitted.expectedImage??captureNativeImageRetirementExpectationV1(image,receipt);let exclusive,failed=false;'
    assert body.count(old)==1
    body=body.replace(old,'admitted=Object.freeze({...admitted,expectedImage:admitted.expectedImage??captureNativeImageRetirementExpectationV1(image,receipt)});let exclusive,failed=false;')
    assert body.count('image,receipt,expected,control')==3
    body=body.replace('image,receipt,expected,control','image,receipt,admitted.expectedImage,control')
    path.write_text(prefix+body+suffix,encoding='utf-8',newline='')
