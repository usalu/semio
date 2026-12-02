from pathlib import Path
root=Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage')
for path,start,end in [(root/'🧱️fixed/🟦️.ts','export async function retireNativeFixedPlatformV1(', '/** 🛡️ Executes the same canonical retirement guards'),(root/'🍎️image/🟦️.ts','export async function retireNativeImageStorageV1(', '/** 🛡️')]:
    text=path.read_text(encoding='utf-8')
    first=text.index(start); last=text.index(end,first)
    prefix,body,suffix=text[:first],text[first:last],text[last:]
    marker='requireNativeImageUnlinkedV1(directory);let exclusive,failed=false;'
    assert body.count(marker)==1
    body=body.replace(marker,'requireNativeImageUnlinkedV1(directory);const expected=admitted.expectedImage??captureNativeImageRetirementExpectationV1(image,receipt);requireNativeImageRetirementExpectationV1(image,receipt,expected,control);let exclusive,failed=false;')
    assert body.count('admitted.expectedImage')==4
    first_occurrence=body.index('admitted.expectedImage')+len('admitted.expectedImage')
    body=body[:first_occurrence]+body[first_occurrence:].replace('admitted.expectedImage','expected')
    if '🍎️image' in str(path):
        old='requireNativeImageRetirementStateV1, requireNativeImageRetirementExpectationV1'
        assert prefix.count(old)==1
        prefix=prefix.replace(old,'requireNativeImageRetirementStateV1, requireNativeImageRetirementExpectationV1, captureNativeImageRetirementExpectationV1')
    path.write_text(prefix+body+suffix,encoding='utf-8',newline='')
