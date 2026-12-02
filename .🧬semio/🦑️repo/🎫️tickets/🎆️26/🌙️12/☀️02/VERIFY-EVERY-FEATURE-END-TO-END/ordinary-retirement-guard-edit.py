from pathlib import Path
root=Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage')
old='const expected=admitted.expectedImage??captureNativeImageRetirementExpectationV1(image,receipt);requireNativeImageRetirementExpectationV1(image,receipt,expected,control);let exclusive,failed=false;'
new='const expected=admitted.expectedImage??captureNativeImageRetirementExpectationV1(image,receipt);let exclusive,failed=false;'
for path in (root/'🧱️fixed/🟦️.ts',root/'🍎️image/🟦️.ts'):
    text=path.read_text(encoding='utf-8');assert text.count(old)==1
    path.write_text(text.replace(old,new),encoding='utf-8',newline='')
